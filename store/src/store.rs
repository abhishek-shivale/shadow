use std::{collections::HashMap};

use crate::{Result, ShadowError};

#[derive(Default)]
pub struct Shadow {
    store: HashMap<Vec<u8>, Vec<u8>>,
}

impl Shadow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn remove(&mut self, k: &[u8]) -> Result<Option<Vec<u8>>> {
        Ok(self.store.remove(k))
    }

    pub fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>> {
        Ok(self.store.get(key).cloned())
    }

    pub fn put(&mut self, k: impl Into<Vec<u8>>, v: impl Into<Vec<u8>>) -> Result<Option<Vec<u8>>> {
        let k = k.into(); // re-assigning
        if k.is_empty() {
            return Err(ShadowError::EmptyKey);
        }
        Ok(self.store.insert(k, v.into()))
    }
}

#[cfg(test)]
pub mod test {
    use super::*;

    fn init_shadow() -> Shadow {
        Shadow::new()
    }

    #[test]
    fn put_value() -> Result<()> {
        let mut shadow = self::init_shadow();
        shadow.put("Age", "Abhishek")?;
        shadow.put("Age", "Adinath")?;
        let get_value = shadow.get(b"Age")?;
        assert_eq!(get_value.as_deref(), Some(&b"Adinath"[..]));
        Ok(())
    }

    #[test]
    fn remove_value() -> Result<()> {
        let mut shadow = self::init_shadow();
        shadow.put("Age", "Abhishek")?;
        shadow.remove(b"Age")?;
        let get_value = shadow.get(b"Age")?;
        assert_eq!(get_value, None);
        Ok(())
    }

    #[test]
    fn get_value() -> Result<()> {
        let mut shadow = self::init_shadow();
        shadow.put("Age", "Abhishek")?;
        let get_value = shadow.get(b"Age")?;
        assert_eq!(get_value.as_deref(), Some(&b"Abhishek"[..]));
        Ok(())
    }

    #[test]
    fn put_empty_key_fails() {
        let mut shadow = self::init_shadow();
        let result = shadow.put("", "Abhishek");
        assert!(matches!(result, Err(ShadowError::EmptyKey)));
    }

    #[test]
    fn get_missing_key_is_none() -> Result<()> {
        let shadow = self::init_shadow();
        let get_value = shadow.get(b"missing")?;
        assert_eq!(get_value, None);
        Ok(())
    }

    #[test]
    fn binary_key_round_trips() -> Result<()> {
        let mut shadow = self::init_shadow();
        let key = vec![0xff, 0x00];
        let value = vec![0x00, 0xfe, 0xff];
        // Guard: the test only means something if neither is valid UTF-8.
        assert!(std::str::from_utf8(&key).is_err());
        assert!(std::str::from_utf8(&value).is_err());

        shadow.put(key.clone(), value.clone())?;
        assert_eq!(shadow.get(&key)?, Some(value));
        Ok(())
    }

    #[test]
    fn trailing_zero_makes_distinct_key() -> Result<()> {
        let mut shadow = self::init_shadow();
        shadow.put(b"a", b"plain")?;
        shadow.put(b"a\0", b"with_nul")?;
        assert_eq!(shadow.get(b"a")?.as_deref(), Some(&b"plain"[..]));
        assert_eq!(shadow.get(b"a\0")?.as_deref(), Some(&b"with_nul"[..]));
        Ok(())
    }

    #[test]
    fn empty_byte_key_fails() {
        let mut shadow = self::init_shadow();
        let result = shadow.put(Vec::new(), b"v");
        assert!(matches!(result, Err(ShadowError::EmptyKey)));
    }
}
