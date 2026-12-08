Name:           ar-odia
Version:        1.0.0
Release:        1%{?dist}
Summary:        High-speed phonetic Odia transliteration desktop editor & system-wide IBus IME
License:        MIT
URL:            https://github.com/odia-input-tool

Requires:       webkit2gtk4.1, gtk3, ibus, google-noto-sans-oriya-fonts, hicolor-icon-theme, python3-gobject

%description
AR Odia Input Tool is a modern, high-precision phonetic transliteration
desktop editor and system-wide IBus input method engine for the Odia (ଓଡ଼ିଆ) language, rebuilt in pure Rust.

%install
rm -rf %{buildroot}
mkdir -p %{buildroot}%{_bindir}
mkdir -p %{buildroot}%{_libdir}
mkdir -p %{buildroot}%{_libexecdir}
mkdir -p %{buildroot}%{_datadir}/ar-odia
mkdir -p %{buildroot}%{_datadir}/applications
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/scalable/apps
mkdir -p %{buildroot}%{_datadir}/ibus/component

install -m 755 %{_sourcedir}/odia-desktop %{buildroot}%{_bindir}/ar-odia-app
install -m 755 %{_sourcedir}/odia-cli %{buildroot}%{_bindir}/odia-cli
install -m 755 %{_sourcedir}/libodia_engine.so %{buildroot}%{_libdir}/libodia_engine.so
install -m 755 %{_sourcedir}/ibus-engine-ar-odia %{buildroot}%{_libexecdir}/ibus-engine-ar-odia
install -m 644 %{_sourcedir}/ar-odia.xml %{buildroot}%{_datadir}/ibus/component/ar-odia.xml
install -m 644 %{_sourcedir}/odia_bundle.bin %{buildroot}%{_datadir}/ar-odia/odia_bundle.bin
install -m 644 %{_sourcedir}/ar-odia.desktop %{buildroot}%{_datadir}/applications/ar-odia.desktop
install -m 644 %{_sourcedir}/ar-odia.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/ar-odia.svg

%post
/bin/touch --no-create %{_datadir}/icons/hicolor &>/dev/null || :
%{_bindir}/gtk-update-icon-cache %{_datadir}/icons/hicolor &>/dev/null || :
%{_bindir}/update-desktop-database &>/dev/null || :
%{_bindir}/ibus write-cache --system &>/dev/null || :

%postun
if [ $1 -eq 0 ] ; then
    /bin/touch --no-create %{_datadir}/icons/hicolor &>/dev/null || :
    %{_bindir}/gtk-update-icon-cache %{_datadir}/icons/hicolor &>/dev/null || :
    %{_bindir}/update-desktop-database &>/dev/null || :
    %{_bindir}/ibus write-cache --system &>/dev/null || :
fi

%posttrans
%{_bindir}/gtk-update-icon-cache %{_datadir}/icons/hicolor &>/dev/null || :
%{_bindir}/update-desktop-database &>/dev/null || :
%{_bindir}/ibus write-cache --system &>/dev/null || :

%files
%{_bindir}/ar-odia-app
%{_bindir}/odia-cli
%{_libdir}/libodia_engine.so
%{_libexecdir}/ibus-engine-ar-odia
%{_datadir}/ibus/component/ar-odia.xml
%dir %{_datadir}/ar-odia
%{_datadir}/ar-odia/odia_bundle.bin
%{_datadir}/applications/ar-odia.desktop
%{_datadir}/icons/hicolor/scalable/apps/ar-odia.svg

%changelog
* Fri Nov 13 2026 AR Contributors <info@odia-input.org> - 1.0.0-1
- Added system-wide IBus input method engine with floating candidate lookup table.
