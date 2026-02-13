use bytes::Buf;
use std::io::{Cursor, Read};

#[derive(Debug, Clone, PartialEq)]
pub enum RespValue {
    SimpleString(String),
    Error(String),
    Integer(i64),
    BulkString(Option<String>),
    Array(Vec<RespValue>),
    Null,
}

impl RespValue {
    pub fn parse(data: &[u8]) -> Result<(Self, usize), String> {
        let mut cursor = Cursor::new(data);
        parse_value(&mut cursor)
    }

    pub fn encode(&self) -> String {
        match self {
            RespValue::SimpleString(s) => format!("+{}\r\n", s),
            RespValue::Error(s) => format!("-{}\r\n", s),
            RespValue::Integer(n) => format!(":{}\r\n", n),
            RespValue::BulkString(Some(s)) => format!("${}\r\n{}\r\n", s.len(), s),
            RespValue::BulkString(None) => format!("$-1\r\n"),
            RespValue::Array(arr) => {
                let mut result = format!("*{}\r\n", arr.len());
                for item in arr {
                    result.push_str(&item.encode());
                }
                result
            }
            RespValue::Null => "$-1\r\n".to_string(),
        }
    }

    pub fn to_string(&self) -> Option<String> {
        match self {
            RespValue::SimpleString(s) => Some(s.clone()),
            RespValue::BulkString(s) => s.clone(),
            RespValue::Integer(n) => Some(n.to_string()),
            _ => None,
        }
    }

    pub fn to_integer(&self) -> Option<i64> {
        match self {
            RespValue::Integer(n) => Some(*n),
            RespValue::SimpleString(s) | RespValue::BulkString(Some(s)) => s.parse().ok(),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[RespValue]> {
        match self {
            RespValue::Array(arr) => Some(arr),
            _ => None,
        }
    }
}

fn parse_value(cursor: &mut Cursor<&[u8]>) -> Result<(RespValue, usize), String> {
    let start = cursor.position() as usize;
    let byte = cursor.get_u8();
    let cmd = byte as char;

    match cmd {
        '+' => parse_simple_string(cursor),
        '-' => parse_error(cursor),
        ':' => parse_integer(cursor),
        '$' => parse_bulk_string(cursor),
        '*' => parse_array(cursor),
        _ => Err(format!("Unknown command: {}", cmd)),
    }
}

fn parse_simple_string(cursor: &mut Cursor<&[u8]>) -> Result<(RespValue, usize), String> {
    let line = read_line(cursor)?;
    Ok((RespValue::SimpleString(line), cursor.position() as usize))
}

fn parse_error(cursor: &mut Cursor<&[u8]>) -> Result<(RespValue, usize), String> {
    let line = read_line(cursor)?;
    Ok((RespValue::Error(line), cursor.position() as usize))
}

fn parse_integer(cursor: &mut Cursor<&[u8]>) -> Result<(RespValue, usize), String> {
    let line = read_line(cursor)?;
    let n = line.parse::<i64>().map_err(|e: std::num::ParseIntError| e.to_string())?;
    Ok((RespValue::Integer(n), cursor.position() as usize))
}

fn parse_bulk_string(cursor: &mut Cursor<&[u8]>) -> Result<(RespValue, usize), String> {
    let line = read_line(cursor)?;
    let len = line.parse::<i64>().map_err(|e: std::num::ParseIntError| e.to_string())?;
    
    if len == -1 {
        return Ok((RespValue::BulkString(None), cursor.position() as usize));
    }
    
    let len = len as usize;
    let mut buf = vec![0u8; len];
    cursor.read_exact(&mut buf).map_err(|e: std::io::Error| e.to_string())?;
    
    // Read \r\n
    let mut crlf = [0u8; 2];
    cursor.read_exact(&mut crlf).map_err(|e: std::io::Error| e.to_string())?;
    
    let s = String::from_utf8(buf).map_err(|e: std::string::FromUtf8Error| e.to_string())?;
    Ok((RespValue::BulkString(Some(s)), cursor.position() as usize))
}

fn parse_array(cursor: &mut Cursor<&[u8]>) -> Result<(RespValue, usize), String> {
    let line = read_line(cursor)?;
    let count = line.parse::<i64>().map_err(|e: std::num::ParseIntError| e.to_string())?;
    
    if count == -1 {
        return Ok((RespValue::Null, cursor.position() as usize));
    }
    
    let count = count as usize;
    let mut items = Vec::with_capacity(count);
    
    for _ in 0..count {
        let (value, _) = parse_value(cursor)?;
        items.push(value);
    }
    
    Ok((RespValue::Array(items), cursor.position() as usize))
}

fn read_line(cursor: &mut Cursor<&[u8]>) -> Result<String, String> {
    let data = cursor.get_ref();
    let pos = cursor.position() as usize;
    
    if pos >= data.len() {
        return Err("Unexpected end of data".to_string());
    }
    
    let mut end = pos;
    while end < data.len() - 1 {
        if data[end] == b'\r' && data[end + 1] == b'\n' {
            break;
        }
        end += 1;
    }
    
    let line = String::from_utf8(data[pos..end].to_vec()).map_err(|e| e.to_string())?;
    cursor.set_position((end + 2) as u64);
    Ok(line)
}

pub fn encode_simple_string(s: &str) -> String {
    format!("+{}\r\n", s)
}

pub fn encode_error(s: &str) -> String {
    format!("-{}\r\n", s)
}

pub fn encode_integer(n: i64) -> String {
    format!(":{}\r\n", n)
}

pub fn encode_bulk_string(s: &str) -> String {
    format!("${}\r\n{}\r\n", s.len(), s)
}

pub fn encode_null() -> String {
    "$-1\r\n".to_string()
}

pub fn encode_array(values: &[RespValue]) -> String {
    let mut result = format!("*{}\r\n", values.len());
    for v in values {
        result.push_str(&v.encode());
    }
    result
}
