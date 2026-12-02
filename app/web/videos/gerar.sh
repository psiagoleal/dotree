#!/usr/bin/env bash
# Caminho relativo: app/web/videos/gerar.sh
#
# MT-48: gera do zero os videos do dotree, um por funcionalidade e o completo, a partir do
# roteiro em roteiro.ts. Roda de dentro de app/web (com o pnpm do Corepack, chamado de fora
# dela, o Corepack nao acha o "packageManager" do package.json e recusa a versao):
#
#   bash videos/gerar.sh                 # tudo: build, gravacao e MP4
#   SO="03 07" bash videos/gerar.sh      # so algumas cenas (pelo prefixo do id; 00 = completo)
#   PULAR_BUILD=1 bash videos/gerar.sh   # usa a build que ja esta em build/
#
# Saida em videos/saida: <id>.webm, gravado pelo Playwright, e <id>.mp4 (H.264), se houver
# um ffmpeg no PATH (o que vem com o Playwright so grava WebM). Os videos vao como anexos
# da release, nao para o repositorio.
set -euo pipefail
cd "$(dirname "$0")/.."
export BASE_PATH=${BASE_PATH:-/dotree}

if [[ -z ${PULAR_BUILD:-} ]]; then pnpm run build; fi
rm -f videos/saida/*.webm videos/saida/*.mp4
pnpm exec playwright test -c playwright.videos.config.ts

if command -v ffmpeg > /dev/null; then
  for w in videos/saida/*.webm; do
    ffmpeg -hide_banner -loglevel error -y -i "$w" -c:v libx264 -preset slow -crf 22 \
      -pix_fmt yuv420p -movflags +faststart -an "${w%.webm}.mp4"
  done
else
  echo "sem ffmpeg no PATH: ficam so os WebM (no Ubuntu: sudo apt install ffmpeg)" >&2
fi
ls -l videos/saida
