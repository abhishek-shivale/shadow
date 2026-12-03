use std::{collections::HashMap};

#[derive(Default)]
pub struct Shadow {
    store: HashMap<String, String>,
}

impl Shadow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn remove(&mut self, k: &String) -> Option<String> {
        self.store.remove(k)
    }

    pub fn get(&mut self, key: &String) -> Option<&String> {
        self.store.get(key)
    }

    pub fn put(&mut self, k: String, v: String) -> Option<String> {
        self.store.insert(k, v)
    }
}

#[cfg(test)]
pub mod test {
    use super::*;
    fn init_shadow() -> Shadow {
        Shadow::new()
    }

    #[test]
    fn put_value() {
        let mut shadow = self::init_shadow();
        let key = String::from("Age");
        let value = String::from("Abhishek");
        shadow.put(key.clone(), value);
        shadow.put(key.clone(), String::from("Adinath"));
        let get_value = shadow.get(&key).unwrap();
        assert_eq!(get_value, "Adinath");
    }

    #[test]
    fn remove_value() {
        let mut shadow = self::init_shadow();
        let key = String::from("Age");
        let value = String::from("Abhishek");
        shadow.put(key.clone(), value);
        shadow.remove(&key);
        let get_value = shadow.get(&key);
        assert_eq!(get_value, None);
    }

    
    #[test]
    fn get_value() {
        let mut shadow = self::init_shadow();
        let key = String::from("Age");
        let value = String::from("Abhishek");
        shadow.put(key.clone(), value.clone());
        let get_value = shadow.get(&key).unwrap();
        assert_eq!(*get_value, value);
    }

}
