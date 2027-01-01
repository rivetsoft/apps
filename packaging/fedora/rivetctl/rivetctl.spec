# Written by utilities/rivet-dev fedora-spec rivetctl from utilities/lib/fedora.sh: change it there.
%global tag rivetctl-v0.11.0
%global top apps-rivetctl-v0.11.0
# Built with the workspace's release profile, which has no debug info to split out.
%global debug_package %{nil}
# C code in crates is linked by rustc, which can't read GCC's LTO objects.
%global _lto_cflags %{nil}
%global _target_dir target

Name:           rivetctl
Version:        0.11.0
Release:        1%{?dist}
Summary:        Install, update and build Rivetsoft's apps from the terminal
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

%description
Install, update, remove and build Rivetsoft's apps in a full-screen list, or one command at
a time for scripts. An AI assistant can do the same through rivetctl mcp, and nothing
changes until it confirms.

%prep
%autosetup -n %{top} -a 1
mkdir -p .cargo
cat vendor/.vendor-config.toml >> .cargo/config.toml

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --frozen --offline --release -j %{_smp_build_ncpus} -p rivetctl

%install
install -Dpm755 %{_target_dir}/release/rivetctl %{buildroot}%{_bindir}/rivetctl
install -Dpm644 apps/rivetctl/data/rivetctl-modern.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rivetctl.svg
%files
%license LICENSE-MIT LICENSE-APACHE
%doc apps/rivetctl/README.md apps/rivetctl/CHANGELOG.md
%{_bindir}/rivetctl
%{_datadir}/icons/hicolor/scalable/apps/rivetctl.svg


%changelog
* Fri Jan 01 2027 ulinaaron <2819298+ulinaaron@users.noreply.github.com> - 0.11.0-1
- rivetctl-v0.11.0 (apps/rivetctl/CHANGELOG.md)
