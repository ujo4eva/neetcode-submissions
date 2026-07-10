impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        let mut map_s = HashMap::new();
        let mut map_t = HashMap::new();

        for char in s.chars() {
            *map_s.entry(char).or_insert(0) += 1;
        }

        for char in t.chars() {
            *map_t.entry(char).or_insert(0) += 1;
        }

        map_s == map_t
    }
}
