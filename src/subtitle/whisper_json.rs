use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct WhisperJson {
    pub transcription: Vec<WhisperSegment>,
}

#[derive(Debug, Deserialize)]
pub struct WhisperSegment {
    pub text: String,
    pub tokens: Vec<WhisperToken>,
}

#[derive(Debug, Deserialize)]
pub struct WhisperToken {
    pub text: String,
    pub timestamps: WhisperTimestamps,
    pub offsets: WhisperOffsets,
}

#[derive(Debug, Deserialize)]
pub struct WhisperTimestamps {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Deserialize)]
pub struct WhisperOffsets {
    pub from: u64,
    pub to: u64,
}

use super::model::Subtitle;

pub fn parse_whisper_json(json: &str) -> Result<Vec<Subtitle>, Box<dyn std::error::Error>> {
    let parsed: WhisperJson = serde_json::from_str(json)?;

    let mut subtitles = Vec::new();

    for (index, segment) in parsed.transcription.iter().enumerate() {
        let text = segment
            .tokens
            .iter()
            .filter(|token| !token.text.starts_with("[_"))
            .map(|token| token.text.as_str())
            .collect::<String>()
            .trim()
            .to_string();

        if text.is_empty() {
            continue;
        }

        let start = segment.tokens
            .iter()
            .find(|token| !token.text.starts_with("[_"))
            .map(|token| token.offsets.from)
            .unwrap_or(0);

        let end = segment.tokens
            .iter()
            .rev()
            .find(|token| !token.text.starts_with("[_"))
            .map(|token| token.offsets.to)
            .unwrap_or(start);

        subtitles.push(Subtitle {
            index: index as u32 + 1,
            start,
            end,
            text,
        });
    }

    Ok(subtitles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_whisper_json() {
        let json = std::fs::read_to_string("output/chunks/chunk_0.json").unwrap();

        let subtitles = parse_whisper_json(&json).unwrap();

        let jerk = subtitles.iter()
            .find(|s| s.text.contains("You're a jerk"))
            .unwrap();

        assert_eq!(jerk.start, 12410);
        assert_eq!(jerk.end, 22960);

        println!("{jerk:?}");
    }
}