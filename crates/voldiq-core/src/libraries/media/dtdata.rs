use std::io::Read;

const LOCAL_HEADER_SIZE: usize = 30;
const ENCRYPTED_FLAGS: u16 = (1 << 0) | (1 << 6) | (1 << 13);
const DATA_DESCRIPTOR_FLAG: u16 = 1 << 3;
const MAX_VERSION_PAYLOAD: usize = 64;

fn field_u16(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn field_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn local_member(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    if !bytes.starts_with(b"PK\x03\x04") || field_u16(bytes, 6)? & ENCRYPTED_FLAGS != 0 {
        return None;
    }
    let name_end = LOCAL_HEADER_SIZE + usize::from(field_u16(bytes, 26)?);
    let data_start = name_end + usize::from(field_u16(bytes, 28)?);
    Some((
        bytes.get(LOCAL_HEADER_SIZE..name_end)?,
        bytes.get(data_start..)?,
    ))
}

fn version_end(bytes: &[u8]) -> Option<&[u8]> {
    let (name, payload) = local_member(bytes)?;
    if name != b"version" {
        return None;
    }
    let encoded = match field_u16(bytes, 8)? {
        0 if payload.starts_with(b"1\n") => 2,
        8 => {
            let mut decoded = Vec::with_capacity(3);
            let mut stream = flate2::bufread::DeflateDecoder::new(
                &payload[..payload.len().min(MAX_VERSION_PAYLOAD)],
            );
            (&mut stream).take(3).read_to_end(&mut decoded).ok()?;
            if decoded != b"1\n" {
                return None;
            }
            usize::try_from(stream.total_in()).ok()?
        }
        _ => return None,
    };
    let rest = payload.get(encoded..)?;
    if field_u16(bytes, 6)? & DATA_DESCRIPTOR_FLAG != 0 {
        let descriptor = rest.strip_prefix(b"PK\x07\x08").unwrap_or(rest);
        if field_u32(descriptor, 4)? as usize != encoded || field_u32(descriptor, 8)? != 2 {
            return None;
        }
        descriptor.get(12..)
    } else if field_u32(bytes, 18)? as usize == encoded && field_u32(bytes, 22)? == 2 {
        Some(rest)
    } else {
        None
    }
}

pub(super) fn matches_header(bytes: &[u8]) -> bool {
    let Some((name, _)) = version_end(bytes).and_then(local_member) else {
        return false;
    };
    [b"mask-".as_slice(), b"depth-", b"brush-", b"patch-"]
        .into_iter()
        .find_map(|kind| name.strip_prefix(kind))
        .and_then(|name| name.strip_suffix(b".png"))
        .is_some_and(|digest| digest.len() == 40 && digest.iter().all(u8::is_ascii_hexdigit))
}
