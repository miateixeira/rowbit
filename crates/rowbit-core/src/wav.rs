use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

pub const WAV_HEADER_BYTES: usize = 44;

/// Encode interleaved stereo float samples as 24-bit PCM in a RIFF/WAVE container.
///
/// Samples are clamped to [-1.0, 1.0]. One output frame is 6 bytes (left + right).
pub fn encode_wav_24_stereo(sample_rate: u32, interleaved_stereo: &[f32]) -> io::Result<Vec<u8>> {
    if !interleaved_stereo.len().is_multiple_of(2) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "stereo sample buffer must contain an even number of values",
        ));
    }

    let channels: u16 = 2;
    let bits_per_sample: u16 = 24;
    let bytes_per_sample: u16 = 3;
    let block_align: u16 = channels * bytes_per_sample;
    let byte_rate: u32 = sample_rate
        .checked_mul(block_align as u32)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "byte rate overflow"))?;
    let data_len: u32 = (interleaved_stereo.len() * bytes_per_sample as usize)
        .try_into()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "WAV data too large"))?;
    let riff_size: u32 = 36u32
        .checked_add(data_len)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "RIFF size overflow"))?;

    let mut out = Vec::with_capacity(WAV_HEADER_BYTES + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");

    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&bits_per_sample.to_le_bytes());

    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());

    const FULL_SCALE_24: f32 = 8_388_607.0; // 2^23 - 1
    for &sample in interleaved_stereo {
        let clamped = sample.clamp(-1.0, 1.0);
        let value = (clamped * FULL_SCALE_24).round() as i32;
        out.push((value & 0xff) as u8);
        out.push(((value >> 8) & 0xff) as u8);
        out.push(((value >> 16) & 0xff) as u8);
    }

    Ok(out)
}

/// Write interleaved stereo float samples as a 48 kHz-capable 24-bit WAV.
pub fn write_wav_24_stereo<P: AsRef<Path>>(
    path: P,
    sample_rate: u32,
    interleaved_stereo: &[f32],
) -> io::Result<()> {
    let bytes = encode_wav_24_stereo(sample_rate, interleaved_stereo)?;
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);
    writer.write_all(&bytes)?;
    writer.flush()
}
