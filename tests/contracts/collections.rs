use cdelta_std::collections::Dictionary;

#[test]
fn new_is_empty() {
    assert!(Dictionary::<i64, i64>::new().is_empty());
}
#[test]
fn default_is_empty() {
    assert_eq!(Dictionary::<i64, i64>::default().len(), 0);
}
#[test]
fn missing_query() {
    assert_eq!(Dictionary::<i64, i64>::new().get(&1), None);
}
#[test]
fn missing_mutable_query() {
    assert_eq!(Dictionary::<i64, i64>::new().get_mut(&1), None);
}
#[test]
fn missing_removal() {
    assert_eq!(Dictionary::<i64, i64>::new().remove(&1), None);
}
#[test]
fn inserted_key_is_present() {
    let mut dict = Dictionary::new();
    dict.insert(1, 2);
    assert!(dict.contains(&1));
}
#[test]
fn insert_returns_old_value() {
    let mut dict = Dictionary::new();
    assert_eq!(dict.insert(1, 2), None);
    assert_eq!(dict.insert(1, 3), Some(2));
}
#[test]
fn mutate_by_borrowed_key() {
    let mut dict = Dictionary::new();
    dict.insert("x".to_owned(), 2);
    *dict.get_mut("x").unwrap() += 1;
    assert_eq!(dict.get("x"), Some(&3));
}
#[test]
fn equality_ignores_order() {
    let mut one = Dictionary::new();
    let mut two = Dictionary::new();
    one.insert("a", 1);
    one.insert("b", 2);
    two.insert("b", 2);
    two.insert("a", 1);
    assert!(one == two);
}
#[test]
fn equality_compares_values() {
    let mut one = Dictionary::new();
    let mut two = Dictionary::new();
    one.insert("a", 1);
    two.insert("a", 2);
    assert!(one != two);
}
#[test]
fn equality_compares_keys() {
    let mut one = Dictionary::new();
    let mut two = Dictionary::new();
    one.insert("a", 1);
    two.insert("b", 1);
    assert!(one != two);
}
#[test]
fn values_keep_insertion_order() {
    let mut dict = Dictionary::new();
    dict.insert(8, "one");
    dict.insert(2, "two");
    assert_eq!(dict.values().copied().collect::<Vec<_>>(), ["one", "two"]);
}
#[test]
fn generated_edits_match_ordered_reference() {
    let mut random = crate::Seed::new();
    let mut expected = Vec::new();
    let mut dictionary = Dictionary::new();
    for _ in 0..1024 {
        let key = random.next(32);
        let index = expected.iter().position(|(existing, _)| *existing == key);
        if random.next(2) == 0 {
            let removed = index.map(|index| expected.remove(index).1);
            assert_eq!(dictionary.remove(&key), removed);
        } else {
            let value = random.next(8192);
            let previous = if let Some(index) = index {
                Some(std::mem::replace(&mut expected[index].1, value))
            } else {
                expected.push((key, value));
                None
            };
            assert_eq!(dictionary.insert(key, value), previous);
        }
        assert!(
            dictionary
                .items()
                .map(|(key, value)| (*key, *value))
                .eq(expected.iter().copied())
        );
    }
}
