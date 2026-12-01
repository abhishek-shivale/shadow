use std::collections::HashMap;

#[derive(Default)]
pub struct Shadow {
    store: HashMap<String, String>,
}

impl Shadow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, k: String, v: String) -> Option<String> {
        self.store.insert(k, v)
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
    fn add_value() {
        let mut shadow = self::init_shadow();
        let key = String::from("Age");
        let value = String::from("Abhishek");
        shadow.add(key.clone(), value);
        let get_value = shadow.get(&key).unwrap();
        assert_eq!(get_value, "Abhishek");
    }

    #[test]
    fn put_value() {
        let mut shadow = self::init_shadow();
        let key = String::from("Age");
        let value = String::from("Abhishek");
        shadow.add(key.clone(), value);
        shadow.put(key.clone(), String::from("Adinath"));
        let get_value = shadow.get(&key).unwrap();
        assert_eq!(get_value, "Adinath");
    }

    #[test]
    fn get_missing_key_returns_none() {
        let mut shadow = init_shadow();
        assert_eq!(shadow.get(&String::from("Nope")), None);
    }

    #[test]
    fn add_existing_key_overwrites_and_returns_old() {
        let mut shadow = init_shadow();
        let key = String::from("Name");
        assert_eq!(shadow.add(key.clone(), String::from("A")), None);
        assert_eq!(
            shadow.add(key.clone(), String::from("B")),
            Some(String::from("A"))
        );
        assert_eq!(shadow.get(&key).unwrap(), "B");
    }

    #[test]
    fn remove_deletes_key() {
        let mut shadow = init_shadow();
        let key = String::from("City");
        shadow.add(key.clone(), String::from("Pune"));
        assert_eq!(shadow.remove(&key), Some(String::from("Pune")));
        assert_eq!(shadow.get(&key), None);
    }

    #[test]
    fn remove_missing_key_returns_none() {
        let mut shadow = init_shadow();
        assert_eq!(shadow.remove(&String::from("Nope")), None);
    }

    #[test]
    fn put_existing_key_replaces_value() {
        let mut shadow = init_shadow();
        let key = String::from("Lang");
        shadow.add(key.clone(), String::from("Go"));
        assert_eq!(
            shadow.put(key.clone(), String::from("Rust")),
            Some(String::from("Go"))
        );
        assert_eq!(shadow.get(&key).unwrap(), "Rust");
    }

    #[test]
    fn put_missing_key_inserts_value() {
        let mut shadow = init_shadow();
        let key = String::from("New");
        shadow.put(key.clone(), String::from("Value"));
        assert_eq!(shadow.get(&key).unwrap(), "Value");
    }
}
