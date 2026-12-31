#!/bin/bash
# Abre o jogo na nuvem com placa emulada e grava a janela. Uso: ver.sh saida segundos < comandos do xdotool
# Antes: apt-get install mesa-vulkan-drivers xvfb xdotool imagemagick libxkbcommon-x11-0; cargo build --release -p jogo
Xvfb :77 -screen 0 1600x900x24 >/dev/null 2>&1 & X=$!
sleep 1; export DISPLAY=:77 VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
$(dirname "$0")/../target/release/anabasis > $1.log 2>&1 & A=$!
for k in $(seq 1 ${ESPERA:-3}); do sleep 1; xdotool search --name Anabasis >/dev/null 2>&1 && break; done; sleep 1; W=$(xdotool search --name Anabasis | head -1); xdotool windowsize $W 1600 900 windowmove $W 0 0 windowfocus $W; sleep $2
bash -s
xdotool getwindowname $W; import -window root $1.png
kill $A; sleep .3; kill $X; tail -${3:-15} $1.log
