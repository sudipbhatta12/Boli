#!/usr/bin/env bash
# Linux x86-64, GNOME and Python 3.12. No root permissions required.
set -eu
umask 077
cd "$(dirname "$0")"
root="$HOME/.local/share/boli"
if [[ -e "$root/boli" ]];then
    echo "An installation already exists at $root. Back it up and stop it before replacing it." >&2
    exit 1
fi
mkdir -p "$root" "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.config/systemd/user"
python3.12 -m venv "$root/.venv"
py=$root/.venv/bin/python
"$py" -m pip install -r requirements.txt
"$py" build.py
lib=$("$py" -c 'import sysconfig;print(sysconfig.get_config_var("LIBDIR"))')
rustc --edition 2021 -O native/infer.rs -L "$lib" -l python3.12 -C "link-arg=-Wl,-rpath,$lib" -o "$root/infer"
if [[ " $* " == *" --cuda "* ]];then
    "$py" -m pip install nvidia-cublas-cu12 nvidia-cudnn-cu12 nvidia-cuda-runtime-cu12
    "$py" -m pip install --no-deps --target "$root/cuda-runtime" onnxruntime-gpu==1.23.2 nvidia-cufft-cu12 nvidia-curand-cu12
fi
BOLI_MODELS="$root" "$py" models.py "$@"
touch "$root/standalone"
install -m644 assets/*.png "$root/"
rustc --edition 2021 -O native/main.rs -o "$root/boli"
ln -s "$root/boli" "$HOME/.local/bin/boli"
cat >"$HOME/.local/share/applications/boli.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=बोली
Exec="$HOME/.local/bin/boli"
Icon=$root/boli.png
StartupWMClass=Boli
Categories=Utility;Accessibility;
Keywords=Boli;Nepali;Voice;Dictation;
EOF
install -m644 native/boli-login.service "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now boli-login.service
"$root/boli" --show
