# parakeet_cli via Docker Compose

## 1) Prepare files

```bash
cd tools/parakeet_cli
mkdir -p models/tdt data
```

Put Parakeet TDT ONNX files in `models/tdt/`:
- `encoder-model.onnx`
- `encoder-model.onnx.data`
- `decoder_joint-model.onnx`
- `vocab.txt`

Put input audio in `data/` as 16kHz mono WAV (e.g. `sample.wav`).

## 2) Build

```bash
docker compose build
```

## 3) Run

```bash
docker compose run --rm parakeet-cli
```

## 4) Override input quickly

```bash
docker compose run --rm parakeet-cli \
  --model-dir /models/tdt \
  --wav /data/your.wav \
  --json
```
