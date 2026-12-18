//! Minimal protobuf wire format: varints and the four wire types.

/// A frame that does not follow the protobuf wire format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum WireError {
    /// The buffer ends inside a field.
    #[error("frame truncated")]
    Truncated,
    /// A varint longer than ten bytes.
    #[error("varint too long")]
    BadVarint,
    /// A wire type protobuf does not define (3 and 4 are groups, unsupported).
    #[error("unsupported wire type {0}")]
    BadWireType(u8),
}

/// The value of one field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Value<'a> {
    /// Wire type 0.
    Varint(u64),
    /// Wire type 1.
    Fixed64(u64),
    /// Wire type 2: a string, bytes or a nested message.
    Bytes(&'a [u8]),
    /// Wire type 5.
    Fixed32(u32),
}

/// One field: its number and its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Field<'a> {
    pub number: u32,
    pub value: Value<'a>,
}

/// Iterates over the fields of a message. After an error it yields nothing.
pub(crate) struct Fields<'a> {
    buf: &'a [u8],
}

/// Iterates over the fields of `buf`.
pub(crate) fn fields(buf: &[u8]) -> Fields<'_> {
    Fields { buf }
}

fn read_varint(buf: &mut &[u8]) -> Result<u64, WireError> {
    let mut value = 0u64;
    for i in 0..10 {
        let byte = *buf.get(i).ok_or(WireError::Truncated)?;
        value |= u64::from(byte & 0x7f) << (7 * i);
        if byte & 0x80 == 0 {
            *buf = &buf[i + 1..];
            return Ok(value);
        }
    }
    Err(WireError::BadVarint)
}

fn take<'a>(buf: &mut &'a [u8], len: usize) -> Result<&'a [u8], WireError> {
    if buf.len() < len {
        return Err(WireError::Truncated);
    }
    let (head, tail) = buf.split_at(len);
    *buf = tail;
    Ok(head)
}

fn read_field<'a>(buf: &mut &'a [u8]) -> Result<Field<'a>, WireError> {
    let key = read_varint(buf)?;
    let number = (key >> 3) as u32;
    let value = match (key & 7) as u8 {
        0 => Value::Varint(read_varint(buf)?),
        1 => Value::Fixed64(u64::from_le_bytes(
            take(buf, 8)?.try_into().map_err(|_| WireError::Truncated)?,
        )),
        2 => {
            let len = read_varint(buf)?;
            let len = usize::try_from(len).map_err(|_| WireError::Truncated)?;
            Value::Bytes(take(buf, len)?)
        }
        5 => Value::Fixed32(u32::from_le_bytes(
            take(buf, 4)?.try_into().map_err(|_| WireError::Truncated)?,
        )),
        other => return Err(WireError::BadWireType(other)),
    };
    Ok(Field { number, value })
}

impl<'a> Iterator for Fields<'a> {
    type Item = Result<Field<'a>, WireError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.buf.is_empty() {
            return None;
        }
        let field = read_field(&mut self.buf);
        if field.is_err() {
            self.buf = &[];
        }
        Some(field)
    }
}

/// Appends a varint.
pub(crate) fn put_varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push((value as u8 & 0x7f) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

/// Appends a varint field.
pub(crate) fn put_varint_field(out: &mut Vec<u8>, number: u32, value: u64) {
    put_varint(out, u64::from(number) << 3);
    put_varint(out, value);
}

/// Appends a length-delimited field.
pub(crate) fn put_bytes_field(out: &mut Vec<u8>, number: u32, bytes: &[u8]) {
    put_varint(out, u64::from(number) << 3 | 2);
    put_varint(out, bytes.len() as u64);
    out.extend_from_slice(bytes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varint_round_trips() {
        for value in [0, 1, 127, 128, 300, u64::MAX] {
            let mut out = Vec::new();
            put_varint(&mut out, value);
            assert_eq!(read_varint(&mut out.as_slice()), Ok(value));
        }
    }

    #[test]
    fn negative_one_is_ten_bytes() {
        let mut out = Vec::new();
        put_varint(&mut out, -1i64 as u64);
        assert_eq!(out.len(), 10);
    }

    #[test]
    fn unsupported_wire_type_is_an_error() {
        assert_eq!(fields(&[0x0b]).next(), Some(Err(WireError::BadWireType(3))));
    }

    #[test]
    fn overlong_varint_is_an_error() {
        assert_eq!(fields(&[0xff; 11]).next(), Some(Err(WireError::BadVarint)));
    }

    #[test]
    fn length_past_the_end_is_an_error() {
        assert_eq!(
            fields(&[0x0a, 0x05, 1]).next(),
            Some(Err(WireError::Truncated))
        );
    }
}
