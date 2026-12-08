#![cfg(windows)]
#![allow(non_snake_case)]

mod constants;
mod text_service;
mod ui;

use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, AtomicIsize, Ordering};

use windows::Win32::Foundation::{
    CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, E_INVALIDARG, HINSTANCE, HMODULE, S_FALSE,
    S_OK,
};
use windows::Win32::System::Com::{
    CoCreateInstance, IClassFactory, IClassFactory_Impl, CLSCTX_INPROC_SERVER,
};
use windows::Win32::System::LibraryLoader::{DisableThreadLibraryCalls, GetModuleFileNameW};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteKeyW, RegSetValueExW, HKEY, HKEY_CLASSES_ROOT,
    KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, CLSID_TF_InputProcessorProfiles, GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT, GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
    GUID_TFCAT_TIP_KEYBOARD, ITfCategoryMgr, ITfInputProcessorProfiles,
};
use windows::Win32::UI::WindowsAndMessaging::UnregisterClassW;
use windows_core::{implement, BOOL, ComObject, IUnknown, Interface, Ref, Result, GUID, HRESULT, PCWSTR};

use constants::{
    to_utf16, to_utf16_z, CLSID_AR_ODIA_TEXT_SERVICE, CLSID_STRING, GUID_AR_ODIA_PROFILE,
    ODIA_LANGID, SERVICE_NAME,
};
use text_service::AROdiaTextService;

pub static DLL_REF_COUNT: AtomicI32 = AtomicI32::new(0);
pub static DLL_HINSTANCE: AtomicIsize = AtomicIsize::new(0);

const DLL_PROCESS_DETACH: u32 = 0;
const DLL_PROCESS_ATTACH: u32 = 1;

#[implement(IClassFactory)]
struct CClassFactory;

impl IClassFactory_Impl for CClassFactory_Impl {
    fn CreateInstance(
        &self,
        punkouter: Ref<IUnknown>,
        riid: *const GUID,
        ppvobject: *mut *mut c_void,
    ) -> Result<()> {
        if ppvobject.is_null() || riid.is_null() {
            return Err(E_INVALIDARG.into());
        }
        unsafe {
            *ppvobject = std::ptr::null_mut();
        }
        if punkouter.as_ref().is_some() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }

        let service: IUnknown = AROdiaTextService::new().into();
        unsafe { service.query(&*riid, ppvobject).ok() }
    }

    fn LockServer(&self, flock: BOOL) -> Result<()> {
        if flock.as_bool() {
            DLL_REF_COUNT.fetch_add(1, Ordering::SeqCst);
        } else {
            DLL_REF_COUNT.fetch_sub(1, Ordering::SeqCst);
        }
        Ok(())
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(
    hinst: HINSTANCE,
    reason: u32,
    _reserved: *mut c_void,
) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        DLL_HINSTANCE.store(hinst.0 as isize, Ordering::SeqCst);
        let _ = DisableThreadLibraryCalls(HMODULE(hinst.0));
    } else if reason == DLL_PROCESS_DETACH {
        let cw = to_utf16_z("AR_Odia_Candidate_Window");
        let vk = to_utf16_z("AR_Odia_Visual_Keyboard");
        let _ = UnregisterClassW(PCWSTR(cw.as_ptr()), Some(hinst));
        let _ = UnregisterClassW(PCWSTR(vk.as_ptr()), Some(hinst));
    }
    BOOL(1)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() || rclsid.is_null() || riid.is_null() {
        return E_INVALIDARG;
    }
    *ppv = std::ptr::null_mut();

    if *rclsid != CLSID_AR_ODIA_TEXT_SERVICE {
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    let factory: IClassFactory = ComObject::new(CClassFactory).into_interface();
    factory.query(riid, ppv)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    if DLL_REF_COUNT.load(Ordering::SeqCst) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    let mut path_buf = [0u16; 512];
    let hmod = HMODULE(DLL_HINSTANCE.load(Ordering::Relaxed) as *mut _);
    let len = GetModuleFileNameW(Some(hmod), &mut path_buf) as usize;
    let path_slice = &path_buf[..len];
    let mut path_z = path_slice.to_vec();
    path_z.push(0);

    let subkey_str = format!("CLSID\\{}", CLSID_STRING);
    let subkey_w = to_utf16_z(&subkey_str);
    let service_w = to_utf16_z(SERVICE_NAME);
    let service_no_z = to_utf16(SERVICE_NAME);
    let inproc_w = to_utf16_z("InprocServer32");
    let threading_name_w = to_utf16_z("ThreadingModel");
    let threading_val_w = to_utf16_z("Apartment");

    let mut hkey = HKEY::default();
    if RegCreateKeyExW(
        HKEY_CLASSES_ROOT,
        PCWSTR(subkey_w.as_ptr()),
        Some(0),
        None,
        REG_OPTION_NON_VOLATILE,
        KEY_WRITE,
        None,
        &mut hkey,
        None,
    )
    .is_ok()
    {
        let _ = RegSetValueExW(
            hkey,
            None,
            Some(0),
            REG_SZ,
            Some(u16_as_bytes(&service_w)),
        );

        let mut hsub = HKEY::default();
        if RegCreateKeyExW(
            hkey,
            PCWSTR(inproc_w.as_ptr()),
            Some(0),
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hsub,
            None,
        )
        .is_ok()
        {
            let _ = RegSetValueExW(hsub, None, Some(0), REG_SZ, Some(u16_as_bytes(&path_z)));
            let _ = RegSetValueExW(
                hsub,
                PCWSTR(threading_name_w.as_ptr()),
                Some(0),
                REG_SZ,
                Some(u16_as_bytes(&threading_val_w)),
            );
            let _ = RegCloseKey(hsub);
        }
        let _ = RegCloseKey(hkey);
    }

    if let Ok(profiles) = CoCreateInstance::<_, ITfInputProcessorProfiles>(
        &CLSID_TF_InputProcessorProfiles,
        None,
        CLSCTX_INPROC_SERVER,
    ) {
        let _ = profiles.Register(&CLSID_AR_ODIA_TEXT_SERVICE);
        let _ = profiles.AddLanguageProfile(
            &CLSID_AR_ODIA_TEXT_SERVICE,
            ODIA_LANGID,
            &GUID_AR_ODIA_PROFILE,
            &service_no_z,
            path_slice,
            0,
        );
        let _ = profiles.EnableLanguageProfile(
            &CLSID_AR_ODIA_TEXT_SERVICE,
            ODIA_LANGID,
            &GUID_AR_ODIA_PROFILE,
            true,
        );
    }

    if let Ok(cat_mgr) =
        CoCreateInstance::<_, ITfCategoryMgr>(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)
    {
        for cat in [
            GUID_TFCAT_TIP_KEYBOARD,
            GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
            GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
            GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
        ] {
            let _ = cat_mgr.RegisterCategory(
                &CLSID_AR_ODIA_TEXT_SERVICE,
                &cat,
                &CLSID_AR_ODIA_TEXT_SERVICE,
            );
        }
    }

    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    if let Ok(cat_mgr) =
        CoCreateInstance::<_, ITfCategoryMgr>(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)
    {
        for cat in [
            GUID_TFCAT_TIP_KEYBOARD,
            GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
            GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
            GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
        ] {
            let _ = cat_mgr.UnregisterCategory(
                &CLSID_AR_ODIA_TEXT_SERVICE,
                &cat,
                &CLSID_AR_ODIA_TEXT_SERVICE,
            );
        }
    }

    if let Ok(profiles) = CoCreateInstance::<_, ITfInputProcessorProfiles>(
        &CLSID_TF_InputProcessorProfiles,
        None,
        CLSCTX_INPROC_SERVER,
    ) {
        let _ = profiles.Unregister(&CLSID_AR_ODIA_TEXT_SERVICE);
    }

    let inproc_sub = to_utf16_z(&format!("CLSID\\{}\\InprocServer32", CLSID_STRING));
    let clsid_sub = to_utf16_z(&format!("CLSID\\{}", CLSID_STRING));
    let _ = RegDeleteKeyW(HKEY_CLASSES_ROOT, PCWSTR(inproc_sub.as_ptr()));
    let _ = RegDeleteKeyW(HKEY_CLASSES_ROOT, PCWSTR(clsid_sub.as_ptr()));

    S_OK
}

fn u16_as_bytes(slice: &[u16]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(slice.as_ptr() as *const u8, slice.len() * 2) }
}

