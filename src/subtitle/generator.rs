use crate::subtitle::model::Subtitle;
use crate::subtitle::timestamp::format_timestamp;

pub fn generate_srt(subtitles: &[Subtitle]) -> String {
    let mut output = String::new();

    for sub in subtitles {
        let start = format_timestamp(sub.start);
        let end = format_timestamp(sub.end);

        output.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            sub.index,
            start,
            end,
            sub.text
        ));
    }

    output
}