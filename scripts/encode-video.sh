#!/usr/bin/env bash
# Prepare a short demo video for the site.
#
#   scripts/encode-video.sh ~/Movies/duck.mov microduck-walk
#
# Writes to static/videos/:
#   NAME.av1.mp4  smallest file, used by browsers that support AV1
#   NAME.mp4      H.264 fallback that plays everywhere
#   NAME.jpg      still image shown before the video loads
# then prints the front matter to paste into the project's markdown file.
# Audio is removed because the demos play muted.
set -euo pipefail

if [[ $# -ne 2 || ! $2 =~ ^[a-z0-9-]+$ ]]; then
    echo "usage: $0 INPUT NAME   (NAME: lowercase letters, digits, hyphens)" >&2
    exit 1
fi
input=$1
name=$2
out="$(cd "$(dirname "$0")/.." && pwd)/static/videos"
mkdir -p "$out"

# Fit inside 1280x1280 without upscaling, keep even dimensions, cap at 30 fps.
filter="scale='min(1280,iw)':'min(1280,ih)':force_original_aspect_ratio=decrease:force_divisible_by=2,fps='min(30,source_fps)'"
# faststart puts the index first, so playback starts before the download ends.
common=(-an -map_metadata -1 -pix_fmt yuv420p -movflags +faststart)

ffmpeg -v error -y -i "$input" -vf "$filter" "${common[@]}" \
    -c:v libsvtav1 -preset 5 -crf 38 "$out/$name.av1.mp4"
ffmpeg -v error -y -i "$input" -vf "$filter" "${common[@]}" \
    -c:v libx264 -preset slow -crf 26 -profile:v high "$out/$name.mp4"
ffmpeg -v error -y -i "$out/$name.mp4" -frames:v 1 -q:v 5 "$out/$name.jpg"

size=$(ffprobe -v error -select_streams v:0 -show_entries stream=width,height -of csv=p=0:s=x "$out/$name.mp4")
ls -lh "$out/$name".* >&2
cat <<EOF

video:
  name: $name
  width: ${size%x*}
  height: ${size#*x}
  caption: Describe what the video shows
EOF
