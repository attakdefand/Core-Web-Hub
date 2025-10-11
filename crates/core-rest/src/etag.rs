pub fn etag(_bytes:&[u8])->String{ format!("W/\"{}\"", _bytes.len()) }
