use std::{collections::HashMap};

use crate::{Result, ShadowError};

#[derive(Default)]
pub struct Shadow {
    store: HashMap<String, String>,
}

impl Shadow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn remove(&mut self, k: &String) -> Result<Option<String>> {
        Ok(self.store.remove(k))
    }

    pub fn get(&mut self, key: &String) -> Result<Option<&String>> {
        Ok(self.store.get(key))
    }

    pub fn put(&mut self, k: String, v: String) -> Result<Option<String>> {
        if k.is_empty() {
            return Err(ShadowError::EmptyKey);
        }
        Ok(self.store.insert(k, v))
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
        let key = String::from("Age");
        let value = String::from("Abhishek");
        shadow.put(key.clone(), value)?;
        shadow.put(key.clone(), String::from("Adinath"))?;
        let get_value = shadow.get(&key)?;
        assert_eq!(get_value.map(String::as_str), Some("Adinath"));
        Ok(())
    }

    #[test]
    fn remove_value() -> Result<()> {
        let mut shadow = self::init_shadow();
        let key = String::from("Age");
        let value = String::from("Abhishek");
        shadow.put(key.clone(), value)?;
        shadow.remove(&key)?;
        let get_value = shadow.get(&key)?;
        assert_eq!(get_value, None);
        Ok(())
    }

    #[test]
    fn get_value() -> Result<()> {
        let mut shadow = self::init_shadow();
        let key = String::from("Age");
        let value = String::from("Abhishek");
        shadow.put(key.clone(), value.clone())?;
        let get_value = shadow.get(&key)?;
        assert_eq!(get_value, Some(&value));
        Ok(())
    }

    #[test]
    fn put_empty_key_fails() {
        let mut shadow = self::init_shadow();
        let result = shadow.put(String::new(), String::from("Abhishek"));
        assert!(matches!(result, Err(ShadowError::EmptyKey)));
    }

    #[test]
    fn get_missing_key_is_none() -> Result<()> {
        let mut shadow = self::init_shadow();
        let get_value = shadow.get(&String::from("missing"))?;
        assert_eq!(get_value, None);
        Ok(())
    }

}
