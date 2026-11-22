use super::model::Subtitle;

pub struct SubtitleBuffer{
    subtitles:Vec<Subtitle>,
}

impl SubtitleBuffer {
    pub fn new()->Self{
        Self{
            subtitles: Vec::new(),
        }
    }

    pub fn add(&mut self,subtitle:Subtitle){
        self.subtitles.push(subtitle);
    }

    pub fn get_active(&self,timestamp:u64)->Option<Subtitle>{
        self.subtitles.iter().find(|subtitle|{
            timestamp >=subtitle.start && timestamp<subtitle.end
        }).cloned()
    }
}

