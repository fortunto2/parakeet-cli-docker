# parakeet-cli (Docker)

Minimal Rust CLI + Docker Compose wrapper for NVIDIA Parakeet TDT transcription.

## Quick start

```bash
mkdir -p models/tdt data output
# put model files into models/tdt and audio into data/
docker compose build
docker compose run --rm parakeet-cli --model-dir /models/tdt --wav /data/sample.wav --json
```

See `DOCKER.md` for details.
