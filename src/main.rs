mod media;
use media::chunk::calculate_chunk_count;

use media::chunk::{generate_chunks, movie_duration};
fn main() ->Result<(),Box<dyn std::error::Error>> {

    let input = "test-65s.mp4";
let duration = movie_duration(input)?;

let chunks = generate_chunks(input, "output/chunks", duration)?;

for chunk in chunks {
    println!(
        "Chunk {}: {}ms - {}ms | {:?}",
        chunk.index,
        chunk.start_ms,
        chunk.end_ms,
        chunk.audio_path
    );
}

Ok(())
}