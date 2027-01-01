#!/usr/bin/env bash
# Videos live in a storage bucket instead of Git. This looks after them.
#
#   scripts/videos.sh add ~/Movies/duck.mov duck-walking   shrink one for the site
#   scripts/videos.sh upload                               send them all to the bucket
#   scripts/videos.sh check                                is every video the site uses there?
#
# add writes static/videos/NAME.mp4, which Git ignores, and NAME.webp, the still
# shown before it plays. Move the still into static/images/projects/<project>/.
# The sound is removed because the videos play muted.
set -euo pipefail
cd "$(dirname "$0")/.."

project=portfolio-page-491701
bucket=$project-videos
address=${MEDIA_URL:-https://storage.googleapis.com/$bucket}

add() {
    if [[ $# -ne 2 || ! $2 =~ ^[a-z0-9-]+$ ]]; then
        echo "usage: $0 add INPUT NAME   (NAME: lowercase letters, digits, hyphens)" >&2
        exit 1
    fi
    mkdir -p static/videos
    local out=static/videos/$2
    # Fit inside 1280x1280 without upscaling, keep even dimensions, cap at 30 fps.
    # faststart puts the index first, so it plays before the download ends.
    ffmpeg -v error -y -i "$1" -an -map_metadata -1 \
        -vf "scale='min(1280,iw)':'min(1280,ih)':force_original_aspect_ratio=decrease:force_divisible_by=2,fps='min(30,source_fps)'" \
        -pix_fmt yuv420p -c:v libx264 -preset slow -crf 26 -profile:v high -movflags +faststart "$out.mp4"
    ffmpeg -v error -y -i "$out.mp4" -frames:v 1 -c:v libwebp -quality 82 "$out.webp"
    ls -lh "$out".*
}

upload() {
    if ! gcloud storage buckets describe "gs://$bucket" --project "$project" >/dev/null 2>&1; then
        gcloud storage buckets create "gs://$bucket" --project "$project" \
            --location us-east1 --uniform-bucket-level-access
    fi
    # Anyone can watch the videos, but not list or change them.
    gcloud storage buckets add-iam-policy-binding "gs://$bucket" \
        --member allUsers --role roles/storage.legacyObjectReader >/dev/null
    gcloud storage cp static/videos/*.mp4 "gs://$bucket/" --cache-control "public, max-age=604800"
    check
}

# Every video named in content/, in a gallery or as {{media}}/NAME.mp4.
used() {
    grep -rhoE 'video: [a-z0-9-]+|\{\{media\}\}/[a-z0-9-]+' content | sed -E 's|.*[ /]||' | sort -u
}

check() {
    local missing=0 name
    for name in $(used); do
        if curl -sfI "$address/$name.mp4" >/dev/null; then
            echo "ok       $name"
        else
            echo "MISSING  $name"
            missing=1
        fi
    done
    if ((missing)); then
        echo "Some videos aren't at $address. Run: $0 upload" >&2
        exit 1
    fi
}

command=${1:-}
case $command in
    add | upload | check) shift; "$command" "$@" ;;
    *) sed -n '2,10s/^# \{0,1\}//p' "$0"; exit 1 ;;
esac
