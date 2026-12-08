#![cfg(windows)]

use std::ffi::c_void;
use std::path::PathBuf;

use windows::Win32::Foundation::{
    FreeLibrary, CLASS_E_CLASSNOTAVAILABLE, HMODULE, LPARAM, S_FALSE, S_OK, WPARAM,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IClassFactory, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::UI::TextServices::{
    CLSID_TF_ThreadMgr, ITfCompositionSink, ITfKeyEventSink, ITfTextInputProcessor,
    ITfThreadMgr, ITfThreadMgrEventSink,
};
use windows_core::{s, Interface, GUID, HRESULT, PCWSTR};

const CLSID_AR_ODIA_TEXT_SERVICE: GUID = GUID::from_u128(0x8e8170d1_1c2f_4a9f_9c4b_4dc0d88ae52b);

fn dll_path() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir.join("..").join("..").join("..");
    #[cfg(target_arch = "x86")]
    let dll_name = "ar_odia_tsf32.dll";
    #[cfg(not(target_arch = "x86"))]
    let dll_name = "ar_odia_tsf.dll";
    root.join("bin").join(dll_name)
}

#[test]
fn com_class_factory_lifecycle_and_interfaces() {
    let path = dll_path();
    assert!(path.exists(), "Expected built DLL at {}", path.display());
    let path_w: Vec<u16> = path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

        let hmod: HMODULE = LoadLibraryW(PCWSTR(path_w.as_ptr())).expect("LoadLibraryW failed");

        let p_get_obj = GetProcAddress(hmod, s!("DllGetClassObject"))
            .expect("DllGetClassObject export missing");
        let p_can_unload =
            GetProcAddress(hmod, s!("DllCanUnloadNow")).expect("DllCanUnloadNow export missing");
        let _p_reg =
            GetProcAddress(hmod, s!("DllRegisterServer")).expect("DllRegisterServer export missing");
        let _p_unreg = GetProcAddress(hmod, s!("DllUnregisterServer"))
            .expect("DllUnregisterServer export missing");

        type DllGetClassObjectFn =
            unsafe extern "system" fn(*const GUID, *const GUID, *mut *mut c_void) -> HRESULT;
        type DllCanUnloadNowFn = unsafe extern "system" fn() -> HRESULT;

        let dll_get_class_object: DllGetClassObjectFn = std::mem::transmute(p_get_obj);
        let dll_can_unload_now: DllCanUnloadNowFn = std::mem::transmute(p_can_unload);

        assert_eq!(dll_can_unload_now(), S_OK);

        // Wrong CLSID must return CLASS_E_CLASSNOTAVAILABLE
        let wrong_clsid = GUID::from_u128(0x11111111_2222_3333_4444_555555555555);
        let mut raw_wrong: *mut c_void = std::ptr::null_mut();
        assert_eq!(
            dll_get_class_object(&wrong_clsid, &IClassFactory::IID, &mut raw_wrong),
            CLASS_E_CLASSNOTAVAILABLE
        );
        assert!(raw_wrong.is_null());

        // Correct CLSID returns IClassFactory
        let mut raw_factory: *mut c_void = std::ptr::null_mut();
        let hr = dll_get_class_object(
            &CLSID_AR_ODIA_TEXT_SERVICE,
            &IClassFactory::IID,
            &mut raw_factory,
        );
        assert_eq!(hr, S_OK);
        assert!(!raw_factory.is_null());
        let factory = IClassFactory::from_raw(raw_factory);

        // LockServer(true) keeps DLL loaded, LockServer(false) releases it
        factory.LockServer(true).expect("LockServer(true)");
        assert_eq!(dll_can_unload_now(), S_FALSE);
        factory.LockServer(false).expect("LockServer(false)");
        assert_eq!(dll_can_unload_now(), S_OK);

        {
            let tip: ITfTextInputProcessor = factory
                .CreateInstance(None)
                .expect("CreateInstance ITfTextInputProcessor failed");
            assert_eq!(dll_can_unload_now(), S_FALSE);

            let _tm_sink: ITfThreadMgrEventSink = tip.cast().expect("QI ITfThreadMgrEventSink");
            let key_sink: ITfKeyEventSink = tip.cast().expect("QI ITfKeyEventSink");
            let _comp_sink: ITfCompositionSink = tip.cast().expect("QI ITfCompositionSink");

            // Exercise Activate -> OnTestKeyDown -> Deactivate using real Windows ITfThreadMgr
            let thread_mgr: ITfThreadMgr =
                CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER)
                    .expect("CoCreateInstance CLSID_TF_ThreadMgr failed");
            let client_id = thread_mgr.Activate().expect("ThreadMgr Activate failed");
            tip.Activate(&thread_mgr, client_id)
                .expect("TIP Activate failed");

            let eaten_a = key_sink
                .OnTestKeyDown(None, WPARAM(b'A' as usize), LPARAM(0))
                .expect("OnTestKeyDown('A') failed");
            assert!(eaten_a.as_bool(), "Letter 'A' should be eaten by Odia IME");

            let eaten_space = key_sink
                .OnTestKeyDown(None, WPARAM(0x20), LPARAM(0))
                .expect("OnTestKeyDown(SPACE) failed");
            assert!(
                !eaten_space.as_bool(),
                "Space outside active composition should pass through"
            );

            tip.Deactivate().expect("TIP Deactivate failed");
            let _ = thread_mgr.Deactivate();
        }
        drop(factory);

        // After all COM interfaces are dropped, DLL refcount must return to 0
        assert_eq!(
            dll_can_unload_now(),
            S_OK,
            "DLL leaked COM reference after service release"
        );

        let _ = FreeLibrary(hmod);
        CoUninitialize();
    }
}

