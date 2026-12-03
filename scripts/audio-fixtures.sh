#!/usr/bin/env bash
set -euo pipefail

# Genera fixtures de prueba fuera del proyecto, nunca usa una biblioteca existente.
scratch="${TMPDIR:-/tmp/opencode}"
[[ -d "$scratch" ]] || scratch=/tmp
folder="$(mktemp -d "$scratch/spincleaner-audio.XXXXXX")"
python3 - "$folder/fixture.wav" <<'PY'
import math
import struct
import sys
import wave

rate = 44100
with wave.open(sys.argv[1], "wb") as wav:
    wav.setnchannels(1)
    wav.setsampwidth(2)
    wav.setframerate(rate)
    silence = bytes(rate * 2)
    tone = b"".join(struct.pack("<h", int(8000 * math.sin(2 * math.pi * 440 * i / rate))) for i in range(rate))
    wav.writeframes(silence + tone * 2 + silence)
PY
for spec in \
    'mp3 lamemp3enc' \
    'flac flacenc' \
    'ogg vorbisenc ! oggmux' \
    'm4a avenc_aac ! aacparse ! mp4mux' \
    'aac avenc_aac ! aacparse ! audio/mpeg,stream-format=adts'; do
    read -r -a pipeline <<< "$spec"
    gst-launch-1.0 -q filesrc "location=$folder/fixture.wav" \
        ! wavparse ! audioconvert ! "${pipeline[@]:1}" ! filesink "location=$folder/fixture.${pipeline[0]}"
done
printf '%s\n' "$folder"
