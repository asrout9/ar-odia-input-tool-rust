Name:           ar-odia
Version:        1.0.0
Release:        1%{?dist}
Summary:        High-speed phonetic Odia transliteration & typing desktop tool
License:        MIT
URL:            https://github.com/odia-input-tool
Source0:        ar-odia-%{version}.tar.gz

BuildRequires:  gcc, gcc-c++, make, webkit2gtk4.1-devel, gtk3-devel, openssl-devel, desktop-file-utils
Requires:       webkit2gtk4.1, gtk3, ibus, google-noto-sans-oriya-fonts, hicolor-icon-theme

%description
AR Odia Input Tool is a modern, high-precision phonetic transliteration
desktop editor and typing tool for the Odia (ଓଡ଼ିଆ) language, rebuilt in pure Rust.

%prep
%autosetup

%build
cargo build --release -p odia-desktop
cargo build --release -p odia-cli

%install
rm -rf %{buildroot}
mkdir -p %{buildroot}%{_bindir}
mkdir -p %{buildroot}%{_datadir}/ar-odia
mkdir -p %{buildroot}%{_datadir}/applications
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/scalable/apps

install -m 755 target/release/odia-desktop %{buildroot}%{_bindir}/ar-odia-app
install -m 755 target/release/odia-cli %{buildroot}%{_bindir}/odia-cli
install -m 644 data/odia_bundle.bin %{buildroot}%{_datadir}/ar-odia/odia_bundle.bin
install -m 644 packaging/ar-odia.desktop %{buildroot}%{_datadir}/applications/ar-odia.desktop
install -m 644 packaging/ar-odia.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/ar-odia.svg

desktop-file-validate %{buildroot}%{_datadir}/applications/ar-odia.desktop

%post
/bin/touch --no-create %{_datadir}/icons/hicolor &>/dev/null || :
%{_bindir}/gtk-update-icon-cache %{_datadir}/icons/hicolor &>/dev/null || :
%{_bindir}/update-desktop-database &>/dev/null || :

%postun
if [ $1 -eq 0 ] ; then
    /bin/touch --no-create %{_datadir}/icons/hicolor &>/dev/null || :
    %{_bindir}/gtk-update-icon-cache %{_datadir}/icons/hicolor &>/dev/null || :
    %{_bindir}/update-desktop-database &>/dev/null || :
fi

%posttrans
%{_bindir}/gtk-update-icon-cache %{_datadir}/icons/hicolor &>/dev/null || :
%{_bindir}/update-desktop-database &>/dev/null || :

%files
%{_bindir}/ar-odia-app
%{_bindir}/odia-cli
%dir %{_datadir}/ar-odia
%{_datadir}/ar-odia/odia_bundle.bin
%{_datadir}/applications/ar-odia.desktop
%{_datadir}/icons/hicolor/scalable/apps/ar-odia.svg

%changelog
* Fri Nov 13 2026 AR Contributors <info@odia-input.org> - 1.0.0-1
- Enhanced Fedora 45+ packaging with desktop database and icon cache hooks.
- Added bundled CLI test tool and integrated phonetic dictionary bundle.
