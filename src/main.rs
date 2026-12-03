mod playback;
mod subtitle;
mod media;

use std::fs;
use std::process::Command;
use std::sync::{Arc, Mutex};

use media::chunk::{generate_chunks, movie_duration};
use subtitle::buffer::SubtitleBuffer;
use subtitle::generator::generate_srt;
use subtitle::model::Subtitle;
use playback::simulator::PlaybackSimulator;
use subtitle::whisper_json::parse_whisper_json;
use std::sync::atomic::{AtomicU64, Ordering};


fn call_tool(
    audio_path: &str,
    output_path: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let whisper_cli = std::env::var("WHISPER_CLI")
        .unwrap_or_else(|_| "../whisper.cpp/build/bin/whisper-cli".to_string());

    let model_path = std::env::var("WHISPER_MODEL")
        .unwrap_or_else(|_| "../whisper.cpp/models/ggml-small-en.bin".to_string())
        .to_string();

    let output = Command::new(whisper_cli)
        .arg("-f")
        .arg(audio_path)
        .arg("-osrt")
        .arg("-of")
        .arg(output_path)
        .arg("-dtw")
        .arg("small.en")
        .arg("-ojf")
        .arg("-m")
        .arg(model_path)
        .output()?;

    if output.status.success() {
        Ok(())
    } else {
        Err(format!("Whisper failed (exit code: {:?})", output.status).into())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let mpv_mode = args.contains(&"--mpv".to_string());
    let input = args
        .iter()
        .skip(1)
        .skip_while(|a| *a == "--mpv")
        .next()
        .map(|s| s.as_str())
        .unwrap_or("/home/caliz/Documents/test-60s.mp4");
    let duration = movie_duration(input)?;

    let chunks = generate_chunks(
        input,
        "output/chunks",
        duration,
    )?;

    let buffer = Arc::new(Mutex::new(SubtitleBuffer::new()));
    let transcription_buffer = Arc::clone(&buffer);

    let transribed_until = Arc::new(AtomicU64::new(0));
    let transcription_progress = Arc::clone(&transribed_until);

    let transcription_handle = std::thread::spawn(
        move || -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            println!("Background transcription started.");
            let mut all_subtitles: Vec<Subtitle> = Vec::new();

            for chunk in chunks {
                let output_path = format!(
                    "output/chunks/chunk_{}",
                    chunk.index
                );

                println!("Transcribing chunk {}...", chunk.index);

                call_tool(
                    chunk.audio_path.to_str().unwrap(),
                    &output_path,
                )?;

                let json_path = format!("{}.json", output_path);
                let json_content = fs::read_to_string(&json_path)?;

                let mut subtitles = parse_whisper_json(&json_content)
                    .map_err(|e| {
                        format!("Failed to parse chunk {}: {}", chunk.index, e)
                    })?;

                let offset_ms = (chunk.index as u64) * 30_000;

                for (i, subtitle) in subtitles.iter_mut().enumerate() {
                    subtitle.start += offset_ms;
                    subtitle.end += offset_ms;
                    subtitle.index = (all_subtitles.len() + i + 1) as u32;
                }

                {
                    let mut shared_buffer = transcription_buffer.lock().unwrap();

                    for subtitle in &subtitles {
                        shared_buffer.add(subtitle.clone());
                    }
                }

                transcription_progress.store(chunk.end_ms,Ordering::Relaxed);

                all_subtitles.extend(subtitles);

                println!("Chunk {} added to buffer.", chunk.index);
            }

            let combined_srt = generate_srt(&all_subtitles);

            for sub in &all_subtitles {
                let start_ms = sub.start;
                let end_ms = sub.end;
                let text = &sub.text;

                println!("{}:{:02}:{:02},{:03} --> {:02}:{:02},{:03} {}",
                        sub.index,
                        start_ms / 60000, (start_ms %60000) / 60000,start_ms %60000,
                        end_ms / 60000, (end_ms%60000) / 60000,end_ms%60000,
                        text
                    );
            }
            fs::write("output/combined_srt", combined_srt)?;

            println!("Background transcription completed.");

            Ok(())
        },
    );

    let playback_buffer = Arc::clone(&buffer);
    let playback_progress = Arc::clone(&transribed_until);
    let mut simulator = PlaybackSimulator::new(playback_buffer);

    let mut playback_position = 0.0;

    while playback_position < duration*1000.0 {
        println!("Playback: {}ms",playback_position);
        let active_subtitle = simulator.tick(1000);
        let transcribed_until_ms = playback_progress.load(Ordering::Relaxed);
        let playback_position_ms = simulator.position();

        let lookahead_ms = transcribed_until_ms.saturating_sub(playback_position_ms);

        let status = if transcribed_until_ms == 0 {
            "STARTING"
        } else if transcribed_until_ms > playback_position_ms {
            "READY"
        } else {
            "CATCHING UP"
        };

        println!("Status: {}",status);
        println!(
            "Lookahead: {}ms (transcribed until {}ms)",
            lookahead_ms,
            transcribed_until_ms
        );
        if let Some(subtitle) = active_subtitle {
            println!("[{}ms] {}",playback_position + 1000.0,subtitle.text);
        }

        playback_position += 1000.0;
        std::thread::sleep(std::time::Duration::from_secs(1));
    }

    // V2: Live status reporting
    println!("\n--- Live Status ---");
    println!("Transcribed until: {}ms", playback_progress.load(Ordering::Relaxed));
    let pos = simulator.position();
    println!("Playback position: {}ms", pos);
    if playback_progress.load(Ordering::Relaxed) > pos {
        println!("LOOKAHEAD: {}ms of subtitles ahead", playback_progress.load(Ordering::Relaxed) - pos);
    } else {
        println!("Keeping up with playback");
    }

    match transcription_handle.join(){
        Ok(Ok(()))=>println!("transcription thread finished successfully."),
        Ok(Err(e))=>return Err(e.to_string().into()),
        Err(_) => return Err("transcription thread panicked".into()),
    }

    if mpv_mode {
        println!("\n--- MPV Integration ---");
        println!("SRT written to: output/partial_srt");
        println!("Run: mpv your-video.mp4 --sub output/partial_srt");
        println!("---");
    }
    Ok(())
}

