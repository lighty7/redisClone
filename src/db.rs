use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct Database {
    data: Arc<RwLock<HashMap<String, DbValue>>>,
    expires: Arc<RwLock<HashMap<String, Instant>>>,
}

#[derive(Clone, Debug)]
pub enum DbValue {
    String(String),
    Integer(i64),
    List(Vec<String>),
    Set(Vec<String>),
    Hash(HashMap<String, String>),
}

impl Database {
    pub fn new() -> Self {
        Self {
            data: Arc::new(RwLock::new(HashMap::new())),
            expires: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn set(&self, key: String, value: DbValue, ttl_ms: Option<u64>) {
        let mut data = self.data.write().await;
        data.insert(key.clone(), value);
        
        if let Some(ms) = ttl_ms {
            let mut expires = self.expires.write().await;
            expires.insert(key, Instant::now() + Duration::from_millis(ms));
        } else {
            let mut expires = self.expires.write().await;
            expires.remove(&key);
        }
    }

    pub async fn get(&self, key: &str) -> Option<DbValue> {
        if self.is_expired(key).await {
            self.remove(key).await;
            return None;
        }
        let data = self.data.read().await;
        data.get(key).cloned()
    }

    pub async fn del(&self, keys: &[String]) -> usize {
        let mut data = self.data.write().await;
        let mut expires = self.expires.write().await;
        let mut count = 0;
        for key in keys {
            if data.remove(key).is_some() {
                count += 1;
            }
            expires.remove(key);
        }
        count
    }

    pub async fn exists(&self, key: &str) -> bool {
        if self.is_expired(key).await {
            self.remove(key).await;
            return false;
        }
        let data = self.data.read().await;
        data.contains_key(key)
    }

    pub async fn incr(&self, key: &str) -> Option<i64> {
        let mut data = self.data.write().await;
        
        if let Some(value) = data.get_mut(key) {
            match value {
                DbValue::Integer(n) => {
                    *n += 1;
                    return Some(*n);
                }
                DbValue::String(s) => {
                    if let Ok(n) = s.parse::<i64>() {
                        let new_val = n + 1;
                        *value = DbValue::Integer(new_val);
                        return Some(new_val);
                    }
                }
                _ => {}
            }
            None
        } else {
            data.insert(key.to_string(), DbValue::Integer(1));
            Some(1)
        }
    }

    pub async fn decr(&self, key: &str) -> Option<i64> {
        let mut data = self.data.write().await;
        
        if let Some(value) = data.get_mut(key) {
            match value {
                DbValue::Integer(n) => {
                    *n -= 1;
                    return Some(*n);
                }
                DbValue::String(s) => {
                    if let Ok(n) = s.parse::<i64>() {
                        let new_val = n - 1;
                        *value = DbValue::Integer(new_val);
                        return Some(new_val);
                    }
                }
                _ => {}
            }
            None
        } else {
            data.insert(key.to_string(), DbValue::Integer(-1));
            Some(-1)
        }
    }

    pub async fn expire(&self, key: &str, ttl_ms: u64) -> bool {
        let data = self.data.read().await;
        if !data.contains_key(key) {
            return false;
        }
        drop(data);
        
        let mut expires = self.expires.write().await;
        expires.insert(key.to_string(), Instant::now() + Duration::from_millis(ttl_ms));
        true
    }

    pub async fn ttl(&self, key: &str) -> Option<i64> {
        let expires = self.expires.read().await;
        expires.get(key).map(|instant| {
            let remaining = instant.saturating_duration_since(Instant::now());
            remaining.as_millis() as i64
        })
    }

    pub async fn keys(&self, pattern: &str) -> Vec<String> {
        let data = self.data.read().await;
        let expires = self.expires.read().await;
        
        let pattern = pattern.replace("*", ".*").replace("?", ".");
        let regex = regex_lite::Regex::new(&format!("^{}$", pattern)).ok();
        
        data.keys()
            .filter(|k| {
                if expires.contains_key(*k) {
                    if let Some(expired) = expires.get(*k) {
                        if Instant::now() > *expired {
                            return false;
                        }
                    }
                }
                if let Some(ref re) = regex {
                    re.is_match(k)
                } else {
                    k.contains(&pattern.replace(".*", ""))
                }
            })
            .cloned()
            .collect()
    }

    pub async fn type_of(&self, key: &str) -> Option<String> {
        if self.is_expired(key).await {
            return None;
        }
        let data = self.data.read().await;
        data.get(key).map(|v| match v {
            DbValue::String(_) => "string".to_string(),
            DbValue::Integer(_) => "string".to_string(),
            DbValue::List(_) => "list".to_string(),
            DbValue::Set(_) => "set".to_string(),
            DbValue::Hash(_) => "hash".to_string(),
        })
    }

    pub async fn get_all(&self) -> HashMap<String, DbValue> {
        let data = self.data.read().await;
        data.clone()
    }

    async fn is_expired(&self, key: &str) -> bool {
        let expires = self.expires.read().await;
        if let Some(instant) = expires.get(key) {
            return Instant::now() > *instant;
        }
        false
    }

    async fn remove(&self, key: &str) {
        let mut data = self.data.write().await;
        let mut expires = self.expires.write().await;
        data.remove(key);
        expires.remove(key);
    }
}

impl Default for Database {
    fn default() -> Self {
        Self::new()
    }
}
