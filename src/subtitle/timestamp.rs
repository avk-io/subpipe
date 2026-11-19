pub fn format_timestamp(ms:u64)->String{
    let milliseconds = ms%1000;
    let total_seconds = ms/1000;
    let seconds = total_seconds%60;
    let total_minutes = total_seconds/60;
    let minutes = total_minutes%60;
    let hours = total_minutes/60;

    let ftsp = format!("{:02}:{:02}:{:02},{:03}",hours,minutes,seconds,milliseconds);
    return ftsp;
}

pub fn parse_timestamp(input: &str)->Result<u64,String>{
    let  parts:Vec<&str> = input.split(':').collect();
    if parts.len() != 3{
        return Err("Invalid input".to_string());
    };
    let hours = parts[0].parse::<u64>();
    let hours = match hours{
        Ok(value)=>value,
        Err(_)=> return Err("Invalid input".to_string()),
    };
    let minutes = parts[1].parse::<u64>();
    let minutes = match minutes{
        Ok(value)=>value,
        Err(_)=> return Err("Invalid input".to_string()),
    };

    let seconds = parts[2];
    if let Some((sec,ms)) = seconds.split_once(','){
        let sec_value = sec.parse::<u64>();
        let sec_value = match sec_value{
            Ok(value)=>value,
            Err(_)=>return Err("Invalid input".to_string()),
        };
        let ms_value = ms.parse::<u64>();
        let ms_value = match ms_value{
            Ok(value)=>value,
            Err(_)=>return Err("Invalid input".to_string()),
        };

        let milliseconds = (hours*3600 + minutes*60 +sec_value)*1000 + ms_value;
        return Ok(milliseconds);
    }else{
        return Err("Invalid input".to_string());
    }

}
