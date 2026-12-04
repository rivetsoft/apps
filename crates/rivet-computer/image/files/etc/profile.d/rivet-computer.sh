# What a Rivet installs for itself goes in its home folder, since its programs run as a plain
# user: these are the places pip, npm and cargo put programs there.
PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
export PATH NPM_CONFIG_PREFIX="$HOME/.local" PIP_BREAK_SYSTEM_PACKAGES=1
