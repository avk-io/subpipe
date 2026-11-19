use std::process::Command;

pub fn extract_audio(input:&str
                    ,output:&str
                )->Result<(),Box<dyn std::error::Error>>{

                
                let call_ffmpeg = Command::new("ffmpeg")
                    .arg("-y")
                    .arg("-i")
                    .arg(input)
                    .arg("-vn")
                    .arg("-ac")
                    .arg("1")
                    .arg("-ar")
                    .arg("16000")
                    .arg("-c:a")
                    .arg("pcm_s16le")
                    .arg(output)
                    .status()?;

                if call_ffmpeg.success(){
                    Ok(())
                }else{
                    Err("FFmpeg extraction failed".into())
                }

}