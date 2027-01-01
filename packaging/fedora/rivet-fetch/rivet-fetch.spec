# Written by utilities/rivet-dev fedora-spec fetch from utilities/lib/fedora.sh: change it there.
%global tag rivet-fetch-v0.2.1
%global top apps-rivet-fetch-v0.2.1
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target

Name:           rivet-fetch
Version:        0.2.1
Release:        1%{?dist}
Summary:        This computer at a glance in the terminal, beside Rivet the mascot
License:        MIT OR Apache-2.0
URL:            https://github.com/rivetsoft/apps
Source0:        https://github.com/rivetsoft/apps/archive/refs/tags/%{tag}.tar.gz#/%{name}_%{version}.orig.tar.gz
# Every crate it builds with, from cargo vendor: fedora-srpm makes it (docs/fedora.md).
Source1:        %{name}_%{version}.orig-vendor.tar.xz
ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo >= 1.95
BuildRequires:  rust >= 1.95
BuildRequires:  gcc
BuildRequires:  pkgconfig
%if 0%{?suse_version}
%else
Requires:       hicolor-icon-theme
%endif
%if 0%{?suse_version}
BuildRequires:  hicolor-icon-theme
Requires:       hicolor-icon-theme
%endif

%description
Your OS, kernel, uptime, packages, shell, CPU, GPU and memory in the terminal, beside Rivet
the mascot, in your desktop's accent.

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor/.vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivet-fetch

%install
install -Dpm755 %{_target_dir}/release/rivetfetch %{buildroot}%{_bindir}/rivetfetch
install -Dpm644 apps/rivet-fetch/data/rivet-fetch-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rivet-fetch.svg
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivet-fetch/README.md apps/rivet-fetch/CHANGELOG.md
%{_bindir}/rivetfetch
%{_datadir}/icons/hicolor/scalable/apps/rivet-fetch.svg


%changelog
* Thu Dec 31 2026 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.2.1-1
- rivet-fetch-v0.2.1 (apps/rivet-fetch/CHANGELOG.md)
