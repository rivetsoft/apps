# COPR's "make srpm" source method (docs/fedora.md): COPR clones this repository, runs
#   make -f .copr/Makefile srpm outdir=OUT spec=packaging/fedora/APP/APP.spec
# as root in a Fedora chroot with the network on, and builds the source RPM it leaves in OUT
# offline. fedora-srpm fetches the release archive, checks it against the spec's sources file
# and vendors its crates into the source RPM.
root := $(abspath $(dir $(lastword $(MAKEFILE_LIST)))/..)

srpm:
	dnf -y install cargo curl git-core python3 rpm-build tar xz
	sh $(root)/utilities/lib/fedora.sh srpm $(abspath $(spec)) $(abspath $(outdir))
