# subpipe

A local subtitle generation pipeline written in Rust.

Subpipe uses [whisper.cpp](https://github.com/ggml-org/whisper.cpp) to transcribe media ahead of playback. The goal is to have subtitles ready by the time the viewer reaches the corresponding part of the video, rather than making them wait for a complete transcription first.

## Why?

I started this project because I wanted to experiment with live subtitle generation for existing media players.

The basic idea is pretty straightforward:

- Extract audio from a media file.
- Split it into smaller chunks.
- Transcribe those chunks in the background.
- Keep the generated subtitles in a shared buffer.
- Make subtitles available according to the actual playback timestamp.

The important part is that transcription happens ahead of playback. Subtitle timestamps are mapped back to their original positions in the media, not to the time transcription finishes.

## Current state

This is an early prototype. The core pipeline works, including:

- Audio extraction using FFmpeg.
- Chunk-based transcription using whisper.cpp.
- Background transcription while playback is simulated.
- Timestamp adjustment across chunks.
- A shared subtitle buffer queried during playback.

The current playback implementation is a simulator. Integration with MPV or VLC is not implemented yet.

## Built with

- Rust
- FFmpeg / FFprobe
- whisper.cpp

## What's next?

- Experiment with integration into existing media players.
- Improve subtitle segmentation and timing.
- Explore different transcription backends.

## Status

Work in progress. Feedback, suggestions and contributions are welcome.
