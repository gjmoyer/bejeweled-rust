#!/usr/bin/env bash
# Regenerates the cinematic announcer using Microsoft Edge's neural TTS plus
# custom sound design. The generated WAVs are checked into assets/audio, so the
# game itself has no runtime dependency on edge-tts, Python or ffmpeg.
set -euo pipefail
cd "$(dirname "$0")/.."

VOICE="${BEJEWELED_VOICE:-en-US-ChristopherNeural}"
EDGE_TTS="${EDGE_TTS:-edge-tts}"
OUT="assets/audio"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$OUT"

if ! command -v "$EDGE_TTS" >/dev/null 2>&1; then
  echo "edge-tts not found. Install it with: python3 -m pip install edge-tts" >&2
  echo "and/or set EDGE_TTS=/path/to/edge-tts." >&2
  exit 1
fi
if ! command -v ffmpeg >/dev/null 2>&1; then
  echo "ffmpeg is required to build the announcer." >&2
  exit 1
fi

python3 scripts/voice_design.py "$TMP"

# key|spoken text|impact level
lines=(
  "good|Good!|0.16"
  "excellent|Excellent!|0.30"
  "spectacular|Spectacular!|0.38"
  "unbelievable|Unbelievable!|0.42"
  "flame_gem|Flame gem!|0.26"
  "star_gem|Star gem!|0.30"
  "hypercube|Hypercube!|0.34"
  "time_bonus|Time bonus!|0.24"
  "fight|Fight!|0.44"
  "finish_it|Finish it!|0.44"
  "level_complete|Level complete!|0.40"
  "game_over|Game over!|0.46"
)

for entry in "${lines[@]}"; do
  IFS='|' read -r key text impact <<<"$entry"
  raw="$TMP/${key}.mp3"
  mono="$TMP/${key}_mono.wav"
  out="$OUT/voice_${key}.wav"

  # A natural neural read. Pitch is only lowered modestly; much of the extra
  # weight comes from the sub-layer and sound design below.
  "$EDGE_TTS" --voice "$VOICE" --rate="+3%" --pitch="-18Hz" \
    --text "$text" --write-media "$raw" >/dev/null 2>&1
  ffmpeg -hide_banner -loglevel error -y -i "$raw" -ar 44100 -ac 1 "$mono"

  ffmpeg -hide_banner -loglevel error -y \
    -i "$mono" -i "$TMP/announcer_impact.wav" -i "$TMP/announcer_ir.wav" \
    -filter_complex "\
[0:a]silenceremove=start_periods=1:start_threshold=-45dB:start_silence=0.05,\
highpass=f=55,\
equalizer=f=95:t=q:w=1.0:g=3.5,\
equalizer=f=280:t=q:w=1.0:g=-2.5,\
equalizer=f=3300:t=q:w=1.0:g=2.0,\
asetrate=44100*0.95,aresample=44100,atempo=1.025,\
acompressor=threshold=-16dB:ratio=3.5:attack=5:release=120:makeup=3,\
asplit=2[main][gritsrc];\
[gritsrc]highpass=f=900,lowpass=f=6000,\
asoftclip=type=tanh:threshold=0.6:output=1.0,volume=0.12[grit];\
[main][grit]amix=inputs=2:normalize=0,\
asplit=2[voice][subsrc];\
[subsrc]asetrate=22050,aresample=44100,atempo=2.0,\
lowpass=f=1000,volume=0.19[sub];\
[voice][sub]amix=inputs=2:normalize=0,\
pan=stereo|c0=c0|c1=c0,adelay=75|75[voice2];\
[1:a]volume=${impact}[impact];\
[voice2][impact]amix=inputs=2:normalize=0,apad=pad_dur=1.8[pre];\
[2:a]volume=0.82[ir];\
[pre][ir]afir=dry=1.0:wet=0.32:gtype=peak:maxir=3.0,\
highpass=f=45,\
acompressor=threshold=-12dB:ratio=2.5:attack=10:release=180,\
asoftclip=type=tanh:threshold=0.82:output=0.92,\
alimiter=limit=0.95,\
loudnorm=I=-13.5:TP=-1.0:LRA=6,\
atrim=0:3.8,\
silenceremove=start_periods=1:start_threshold=-45dB:start_silence=0.05,\
areverse,\
silenceremove=start_periods=1:start_threshold=-40dB:start_silence=0.22,\
areverse[out]" \
    -map "[out]" -ar 44100 -ac 2 -c:a pcm_s16le "$out"

  printf '  %-16s %s\n' "$key" "$(basename "$out")"
done

rm -f "$OUT/voice_ten_seconds.wav"
echo "Cinematic announcer generated in $OUT using voice: $VOICE"
