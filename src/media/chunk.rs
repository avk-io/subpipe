use std::path::PathBuf;
use std::process::Command;

pub struct AudioChunk {
    pub index:usize,
    pub start_ms:u64,
    pub end_ms:u64,
    pub audio_path:PathBuf
}

pub fn calculate_chunk_count(duration: f64) -> usize {
    (duration / 30.0).ceil() as usize
}

pub fn movie_duration(input_path:&str)->Result<f64,Box<dyn std::error::Error>>{
    let output = Command::new("ffprobe")
        .arg("-v")
        .arg("error")
        .arg("-show_entries")
        .arg("format=duration")
        .arg("-of")
        .arg("default=noprint_wrappers=1:nokey=1")
        .arg(input_path)
        .output()?;

    if !output.status.success(){
        return Err("Ffprobe failed".into());
    }

    let duration_text = String::from_utf8(output.stdout)?;
    let duration = duration_text.trim().parse::<f64>()?;

    Ok(duration)
}

pub fn generate_chunks(
    input_path:&str,
    output_dir:&str,
    duration: f64,
)->Result<Vec<AudioChunk>,Box<dyn std::error::Error>>{
    let chunk_count = calculate_chunk_count(duration);
    let mut chunks:Vec<AudioChunk> = Vec::new();

    for index in 0..chunk_count{
        let start_ms  = (index as u64) * 30_000;
        let end_ms = (start_ms + 30_000).min((duration*1000.0)as u64);
        let chunk_duration = (end_ms - start_ms) as f64 / 1000.0;
        let audio_path = PathBuf::from(format!("{}/chunk_{}.wav",output_dir,index));

        let status = Command::new("ffmpeg")
            .arg("-y")
            .arg("-ss")
            .arg((start_ms as f64 / 1000.0).to_string())
            .arg("-i")
            .arg(input_path)
            .arg("-t")
            .arg(chunk_duration.to_string())
            .arg("-vn")
            .arg("-ac")
            .arg("1")
            .arg("-ar")
            .arg("16000")
            .arg("-c:a")
            .arg("pcm_s16le")
            .arg(&audio_path)
            .status()?;

        if !status.success() {
            return Err("Ffmpeg chunk extraction failed".into());
        }        

        let chunk = AudioChunk{
            index,
            start_ms,
            end_ms,
            audio_path
        };

        chunks.push(chunk);
     }
     Ok(chunks)
}