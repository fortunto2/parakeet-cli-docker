use anyhow::{bail, Result};
use clap::Parser;
use parakeet_rs::{ParakeetTDT, TimestampMode, Transcriber};

#[derive(Parser, Debug)]
#[command(name = "parakeet-cli", about = "Simple CLI for Parakeet TDT transcription")]
struct Args {
    /// Path to model directory (encoder-model.onnx, decoder_joint-model.onnx, vocab.txt, etc.)
    #[arg(long)]
    model_dir: String,

    /// Input WAV file (16kHz, mono)
    #[arg(long)]
    wav: String,

    /// Output as JSON
    #[arg(long, default_value_t = false)]
    json: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let mut rdr = hound::WavReader::open(&args.wav)?;
    let spec = rdr.spec();
    if spec.channels != 1 || spec.sample_rate != 16_000 {
        bail!("input must be mono 16kHz WAV, got channels={} sample_rate={}", spec.channels, spec.sample_rate);
    }

    let samples: Vec<f32> = rdr
        .samples::<i16>()
        .map(|s| s.map(|v| v as f32 / i16::MAX as f32))
        .collect::<Result<_, _>>()?;

    let mut model = ParakeetTDT::from_pretrained(&args.model_dir, None)?;
    let out = model.transcribe_samples(samples, 16_000, 1, Some(TimestampMode::Words))?;

    if args.json {
        let tokens: Vec<_> = out
            .tokens
            .iter()
            .map(|t| serde_json::json!({"start": t.start, "end": t.end, "text": t.text}))
            .collect();
        let payload = serde_json::json!({
            "text": out.text,
            "tokens": tokens
        });
        println!("{}", serde_json::to_string_pretty(&payload)?);
    } else {
        println!("{}", out.text);
    }

    Ok(())
}
