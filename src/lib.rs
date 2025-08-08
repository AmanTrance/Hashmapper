use std::hash::{DefaultHasher, Hash, Hasher};

#[allow(dead_code)]
struct KeyValue<K, V, const C: usize>
where
    K: Hash + Eq,
{
    key: K,
    value: V,
    map: Option<Map<K, V, C>>,
}

#[allow(dead_code)]
struct Map<K, V, const C: usize>
where
    K: Hash + Eq,
{
    state: Box<[Option<KeyValue<K, V, C>>]>,
}

#[allow(dead_code)]
fn minimize(value: usize, capacity: usize) -> usize {
    if value >= capacity {
        minimize(value / capacity, capacity)
    } else {
        value
    }
}

#[allow(dead_code)]
impl<K: Hash + Eq, V, const C: usize> Map<K, V, C> {
    fn add(&mut self, key: K, value: V) -> () {
        let mut hasher: DefaultHasher = DefaultHasher::new();
        key.hash(&mut hasher);
        let i: usize = minimize(hasher.finish() as usize, C);

        match self.state[i] {
            Some(ref mut k) => {
                if k.key == key {
                    k.value = value;
                    return;
                }

                match k.map {
                    Some(ref mut m) => {
                        m.add(key, value);
                    }

                    None => {
                        k.map = Some(Map { state: Box::new([const { None }; C]) });
                        k.map.as_mut().unwrap().add(key, value);
                    }
                }
            }

            None => {
                self.state[i] = Some(KeyValue {
                    key,
                    value,
                    map: None,
                });
            }
        }
    }

    fn get(&mut self, key: K) -> Option<&V> {
        let mut hasher: DefaultHasher = DefaultHasher::new();
        key.hash(&mut hasher);
        let i: usize = minimize(hasher.finish() as usize, C);

        match self.state[i] {
            Some(ref mut k) => {
                if k.key == key {
                    Some(&k.value)
                } else {
                    match k.map {
                        Some(ref mut m) => {
                            m.get(key)
                        }

                        None => None
                    }
                }
            }

            None => None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_add_and_get() {
        let state: Box<[Option<KeyValue<String, i32, 1000>>]> = Box::new([const { None }; 1000]);
        let mut map: Map<String, i32, 1000> = Map { state };
        map.add(String::from("key"), 100);
        map.add(String::from("key"), 200);
        map.add(String::from("keyer"), 200);
        assert!(map.get(String::from("key")) == Some(&200));
    }
}
