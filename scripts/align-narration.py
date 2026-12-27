"""Word-by-word alignment of a narration, fully local (faster-whisper).

  D:/CODAGE/mde-tools/venv/Scripts/python scripts/align-narration.py <audio.wav> --model <dir> --out <transcript.aligned.json>

Writes the format read by packages/mde-core. Times are integer samples of the source file.
Nothing is corrected silently: every adjusted boundary is counted in the summary.
"""
import argparse
import hashlib
import json
import re
import subprocess
import sys
import time
import wave
from pathlib import Path


def merge_numbers(words):
    """Whisper splits "7 260" and "1,3"; the schema expects one number."""
    out = []
    for w in words:
        prev = out[-1] if out else None
        if (prev and re.fullmatch(r"\d{1,3}(?: \d{3})*", prev["w"]) and re.fullmatch(r"\d{3}\W*", w["w"])
                and w["start"] - prev["end"] < 0.25):
            prev.update(w=f'{prev["w"]} {w["w"]}', end=w["end"], confidence=min(prev["confidence"], w["confidence"]))
        elif prev and re.fullmatch(r"\d+", prev["w"]) and re.fullmatch(r"[,.]\d+\W*", w["w"]):
            prev.update(w=prev["w"] + w["w"], end=w["end"], confidence=min(prev["confidence"], w["confidence"]))
        else:
            out.append(dict(w))
    return out


def start_with_voice(words, speech):
    """A word cannot start in silence: move its start to the onset of the voice it runs into."""
    out, moved = [], 0
    for w in words:
        onset = next((a for a, _ in speech if w["start"] < a < w["end"]), None)
        silent = onset is not None and not any(a <= w["start"] < b for a, b in speech)
        moved += silent
        out.append({**w, "start": onset} if silent else dict(w))
    return out, moved


def correct(words, corrections):
    """Explicit spelling fixes: {at, heard, write, start?, reviewed?}. An empty "write" removes the word. Confidence is kept."""
    out = [dict(w) for w in words]
    for c in corrections:
        hit = [w for w in out if w["w"] == c["heard"] and abs(w["start"] - c["at"]) < 0.3]
        if len(hit) != 1:
            raise ValueError(f'Correction "{c["heard"]}" at {c["at"]} s matches {len(hit)} words')
        hit[0]["w"] = c["write"]
        hit[0]["start"] = c.get("start", hit[0]["start"])
        if c.get("reviewed"):
            hit[0]["reviewed"] = True
    return [w for w in out if w["w"]]


def to_samples(words, rate, total):
    """Integer, ordered, non-empty intervals. Returns the words and how many were adjusted."""
    out, adjusted, cursor = [], 0, 0
    shortest = rate // 50
    for w in words:
        a, b = round(w["start"] * rate), round(w["end"] * rate)
        start = max(a, cursor)
        end = min(max(b, start + shortest), total)
        if end <= start:
            raise ValueError(f'"{w["w"]}" does not fit in the audio')
        adjusted += (start, end) != (a, b)
        out.append({"w": w["w"], "start": start, "end": end, "confidence": round(float(w["confidence"]), 3),
                    **({"reviewed": True} if w.get("reviewed") else {})})
        cursor = end
    return out, adjusted


def main():
    p = argparse.ArgumentParser()
    p.add_argument("audio", type=Path)
    p.add_argument("--model", required=True, type=Path)
    p.add_argument("--out", required=True, type=Path)
    p.add_argument("--corrections", type=Path, help="JSON list of {at, heard, write, start?, reviewed?}")
    p.add_argument("--language", default="fr")
    p.add_argument("--threads", type=int, default=2, help="keep the computer usable")
    a = p.parse_args()
    if a.out.exists():
        sys.exit(f"{a.out} already exists: it may hold reviewed words. Choose another --out.")

    with wave.open(str(a.audio), "rb") as f:
        rate, total = f.getframerate(), f.getnframes()
    if 240_000 % rate:
        sys.exit(f"{rate} Hz does not fit the time base: convert the narration to 48000 Hz first.")
    digest = hashlib.sha256()
    with a.audio.open("rb") as f:
        while chunk := f.read(1 << 20):
            digest.update(chunk)

    import numpy as np
    from faster_whisper import WhisperModel
    from faster_whisper.vad import VadOptions, get_speech_timestamps
    t0 = time.perf_counter()
    model = WhisperModel(str(a.model), device="cpu", compute_type="int8", cpu_threads=a.threads, local_files_only=True)
    # Decoded by FFmpeg: faster-whisper 1.2.1 cannot open files with PyAV 19.
    pcm = subprocess.run(["ffmpeg", "-v", "error", "-i", str(a.audio), "-f", "f32le", "-ac", "1", "-ar", "16000", "-"], check=True, capture_output=True).stdout
    sound = np.frombuffer(pcm, np.float32)
    voice = get_speech_timestamps(sound, VadOptions(min_silence_duration_ms=300, speech_pad_ms=0))
    segments, _ = model.transcribe(sound, language=a.language, beam_size=5, word_timestamps=True, condition_on_previous_text=False)
    raw = [{"w": w.word.strip(), "start": w.start, "end": w.end, "confidence": w.probability} for s in segments for w in s.words if w.word.strip()]
    if not raw:
        sys.exit("No word was recognised.")
    timed, moved = start_with_voice(merge_numbers(raw), [(v["start"] / 16000, v["end"] / 16000) for v in voice])
    if a.corrections:
        timed = correct(timed, json.loads(a.corrections.read_text(encoding="utf-8")))
    words, adjusted = to_samples(timed, rate, total)
    a.out.parent.mkdir(parents=True, exist_ok=True)
    result = {"audioSha256": digest.hexdigest(), "sampleRate": rate, "durationSamples": total, "words": words}
    a.out.write_text(json.dumps(result, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(json.dumps({"words": len(words), "adjusted": adjusted, "movedToVoice": moved, "lowConfidence": sum(w["confidence"] < 0.6 for w in words),
                      "audioSec": round(total / rate, 2), "elapsedSec": round(time.perf_counter() - t0, 1)}))


if __name__ == "__main__":
    main()
