# Written by utilities/rivet-dev fedora-spec tui from utilities/lib/fedora.sh: change it there.
%global tag rivet-tui-v0.12.0
%global top apps-rivet-tui-v0.12.0
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target

Name:           rivet-tui
Version:        0.12.0
Release:        1%{?dist}
Summary:        Rivet Manager in the terminal: install, update and build Rivetsoft's apps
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
Requires:       curl
Requires:       tar
Requires:       coreutils
%else
Requires:       hicolor-icon-theme
Requires:       curl
Requires:       tar
Requires:       coreutils
%endif
Suggests:       git-core
Suggests:       rust
Suggests:       cargo
%if 0%{?suse_version}
BuildRequires:  hicolor-icon-theme
Requires:       hicolor-icon-theme
%endif
Obsoletes:      rivetctl < %{version}-%{release}
Provides:       rivetctl = %{version}-%{release}

%description
Install, update, remove and build Rivetsoft's apps in a full-screen list, or one command at
a time for scripts. An AI assistant can do the same through rivet-tui mcp, and nothing
changes until it confirms.

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor/.vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivet-tui

%install
install -Dpm755 %{_target_dir}/release/rivet-tui %{buildroot}%{_bindir}/rivet-tui
install -Dpm644 apps/rivet-tui/data/rivet-tui-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rivet-tui.svg
ln -s rivet-tui %{buildroot}%{_bindir}/rivetctl
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivet-tui/README.md apps/rivet-tui/CHANGELOG.md
%{_bindir}/rivet-tui
%{_datadir}/icons/hicolor/scalable/apps/rivet-tui.svg
%{_bindir}/rivetctl


%changelog
* Sat Jan 02 2027 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.12.0-1
- rivet-tui-v0.12.0 (apps/rivet-tui/CHANGELOG.md)
