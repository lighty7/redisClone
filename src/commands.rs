use crate::db::{Database, DbValue};
use crate::protocol::RespValue;
use std::sync::Arc;

pub async fn execute_command(db: &Database, cmd: &RespValue) -> RespValue {
    let args = match cmd {
        RespValue::Array(arr) => arr,
        _ => return RespValue::Error("Protocol error: expected array".to_string()),
    };

    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments".to_string());
    }

    let command = match &args[0] {
        RespValue::BulkString(Some(s)) | RespValue::SimpleString(s) => s.to_uppercase(),
        _ => return RespValue::Error("ERR invalid command".to_string()),
    };

    match command.as_str() {
        "PING" => execute_ping(args).await,
        "ECHO" => execute_echo(args).await,
        "SET" => execute_set(db, args).await,
        "GET" => execute_get(db, args).await,
        "DEL" => execute_del(db, args).await,
        "EXISTS" => execute_exists(db, args).await,
        "INCR" => execute_incr(db, args).await,
        "DECR" => execute_decr(db, args).await,
        "EXPIRE" => execute_expire(db, args).await,
        "TTL" => execute_ttl(db, args).await,
        "KEYS" => execute_keys(db, args).await,
        "TYPE" => execute_type(db, args).await,
        _ => RespValue::Error(format!("ERR unknown command '{}'", command)),
    }
}

async fn execute_ping(args: &[RespValue]) -> RespValue {
    if args.len() == 1 {
        RespValue::SimpleString("PONG".to_string())
    } else if args.len() == 2 {
        args[1].clone()
    } else {
        RespValue::Error("ERR wrong number of arguments for 'ping' command".to_string())
    }
}

async fn execute_echo(args: &[RespValue]) -> RespValue {
    if args.len() != 2 {
        return RespValue::Error("ERR wrong number of arguments for 'echo' command".to_string());
    }
    args[1].clone()
}

async fn execute_set(db: &Database, args: &[RespValue]) -> RespValue {
    if args.len() < 3 {
        return RespValue::Error("ERR wrong number of arguments for 'set' command".to_string());
    }

    let key = match &args[1] {
        RespValue::BulkString(Some(s)) | RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let value = match &args[2] {
        RespValue::BulkString(Some(s)) | RespValue::SimpleString(s) => DbValue::String(s.clone()),
        RespValue::Integer(n) => DbValue::Integer(*n),
        _ => return RespValue::Error("ERR invalid value".to_string()),
    };

    let mut ttl_ms: Option<u64> = None;
    let mut i = 3;
    while i < args.len() {
        let opt = match &args[i] {
            RespValue::BulkString(Some(s)) | RespValue::SimpleString(s) => s.to_uppercase(),
            _ => {
                i += 1;
                continue;
            }
        };
        
        if opt == "PX" && i + 1 < args.len() {
            if let Some(ms) = args[i + 1].to_integer() {
                ttl_ms = Some(ms as u64);
            }
        }
        i += 2;
    }

    db.set(key, value, ttl_ms).await;
    RespValue::SimpleString("OK".to_string())
}

async fn execute_get(db: &Database, args: &[RespValue]) -> RespValue {
    if args.len() != 2 {
        return RespValue::Error("ERR wrong number of arguments for 'get' command".to_string());
    }

    let key = match &args[1] {
        RespValue::BulkString(Some(s)) | RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    match db.get(&key).await {
        Some(DbValue::String(s)) => RespValue::BulkString(Some(s)),
        Some(DbValue::Integer(n)) => RespValue::BulkString(Some(n.to_string())),
        Some(DbValue::List(arr)) => RespValue::BulkString(Some(arr.join(","))),
        Some(DbValue::Set(arr)) => RespValue::BulkString(Some(arr.join(","))),
        Some(DbValue::Hash(map)) => {
            let s: String = map.iter()
                .map(|(k, v)| format!("{}:{}", k, v))
                .collect::<Vec<_>>()
                .join(",");
            RespValue::BulkString(Some(s))
        }
        None => RespValue::Null,
    }
}

async fn execute_del(db: &Database, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'del' command".to_string());
    }

    let mut keys = Vec::new();
    for i in 1..args.len() {
        if let Some(key) = args[i].to_string() {
            keys.push(key);
        }
    }

    let count = db.del(&keys).await;
    RespValue::Integer(count as i64)
}

async fn execute_exists(db: &Database, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'exists' command".to_string());
    }

    let mut count = 0;
    for i in 1..args.len() {
        if let Some(key) = args[i].to_string() {
            if db.exists(&key).await {
                count += 1;
            }
        }
    }

    RespValue::Integer(count)
}

async fn execute_incr(db: &Database, args: &[RespValue]) -> RespValue {
    if args.len() != 2 {
        return RespValue::Error("ERR wrong number of arguments for 'incr' command".to_string());
    }

    let key = match &args[1] {
        RespValue::BulkString(Some(s)) | RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    match db.incr(&key).await {
        Some(n) => RespValue::Integer(n),
        None => RespValue::Error("ERR value is not an integer or out of range".to_string()),
    }
}

async fn execute_decr(db: &Database, args: &[RespValue]) -> RespValue {
    if args.len() != 2 {
        return RespValue::Error("ERR wrong number of arguments for 'decr' command".to_string());
    }

    let key = match &args[1] {
        RespValue::BulkString(Some(s)) | RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    match db.decr(&key).await {
        Some(n) => RespValue::Integer(n),
        None => RespValue::Error("ERR value is not an integer or out of range".to_string()),
    }
}

async fn execute_expire(db: &Database, args: &[RespValue]) -> RespValue {
    if args.len() != 3 {
        return RespValue::Error("ERR wrong number of arguments for 'expire' command".to_string());
    }

    let key = match &args[1] {
        RespValue::BulkString(Some(s)) | RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let ttl = match args[2].to_integer() {
        Some(n) => n as u64 * 1000,
        None => return RespValue::Error("ERR invalid TTL".to_string()),
    };

    let result = db.expire(&key, ttl).await;
    RespValue::Integer(if result { 1 } else { 0 })
}

async fn execute_ttl(db: &Database, args: &[RespValue]) -> RespValue {
    if args.len() != 2 {
        return RespValue::Error("ERR wrong number of arguments for 'ttl' command".to_string());
    }

    let key = match &args[1] {
        RespValue::BulkString(Some(s)) | RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    match db.ttl(&key).await {
        Some(n) if n > 0 => RespValue::Integer(n),
        Some(_) => RespValue::Integer(-2),
        None => RespValue::Integer(-2),
    }
}

async fn execute_keys(db: &Database, args: &[RespValue]) -> RespValue {
    if args.len() != 2 {
        return RespValue::Error("ERR wrong number of arguments for 'keys' command".to_string());
    }

    let pattern = match &args[1] {
        RespValue::BulkString(Some(s)) | RespValue::SimpleString(s) => s.clone(),
        _ => "*".to_string(),
    };

    let keys = db.keys(&pattern).await;
    let values: Vec<RespValue> = keys.into_iter()
        .map(|k| RespValue::BulkString(Some(k)))
        .collect();
    
    RespValue::Array(values)
}

async fn execute_type(db: &Database, args: &[RespValue]) -> RespValue {
    if args.len() != 2 {
        return RespValue::Error("ERR wrong number of arguments for 'type' command".to_string());
    }

    let key = match &args[1] {
        RespValue::BulkString(Some(s)) | RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    match db.type_of(&key).await {
        Some(t) => RespValue::SimpleString(t),
        None => RespValue::SimpleString("none".to_string()),
    }
}
