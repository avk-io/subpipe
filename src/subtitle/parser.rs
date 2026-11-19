use crate::subtitle::model::Subtitle;
use crate::subtitle::timestamp::parse_timestamp;
use std::collections::HashSet;

pub fn parse_srt(input:&str)-> Result<Vec<Subtitle>, String>{

    let blocks: Vec<&str> = input
    .split("\n\n")
    .filter(|block| !block.trim().is_empty())
    .collect();
    let mut subtitles: Vec<Subtitle> = Vec::new();
    let mut seen:HashSet<u32> = HashSet::new();
    for block in &blocks{
            let lines:Vec<&str> = block.lines().collect();
            if lines.len() < 3 {
                return Err("Malformed subtitle block".to_string());
            }
            let index = lines[0].trim().parse::<u32>();
            let index = match index{
                Ok(value)=>value,
                Err(_)=>return Err("Parsing failed".to_string()),
            };

            let time_stamp:Vec<&str> = lines[1].split("-->").map(|s| s.trim()).collect();
            if time_stamp.len() != 2{
                return Err("Malformed timestamp block".to_string());
            }

            let start = parse_timestamp(time_stamp[0]);
            let start=  match start{
                Ok(value)=>value,
                Err(error) => return Err(error),
            };
            let end =  parse_timestamp(time_stamp[1]);
            let end = match end{
                Ok(value)=>value,
                Err(error)=>return Err(error),
            };

            if start > end{
                return Err("Subtitle end precedes start".to_string());
            }

            let text_lines = &lines[2..];
            let text = text_lines.join("\n");

            if !seen.insert(index){
                return Err(format!("Duplicate subtitle index: {}",index));
            }
            subtitles.push(Subtitle { index, start, end, text });
    }     
    return Ok(subtitles);  
}