// https://leetcode.com/problems/count-caesar-cipher-pairs/
// 3805. Count Caesar Cipher Pairs
pub struct Solution;
impl Solution {
    pub fn count_pairs(words: Vec<String>) -> i64 {
        if words[0].len() == 1 {
            return words.len() as i64 * (words.len() as i64 - 1) / 2;
        }
        let mut cnt = std::collections::HashMap::new();
        for word in words {
            let w = word.as_bytes();
            let mut wv = Vec::with_capacity(w.len() - 1);
            for i in 1..w.len() {
                wv.push((w[i] + 26 - w[i - 1]) % 26);
            }
            *cnt.entry(wv).or_insert(0) += 1;
        }
        let mut result = 0;
        for &count in cnt.values() {
            result += count * (count - 1) / 2;
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn count_pairs() {
        assert_eq!(Solution::count_pairs(vec_str!["fusion", "layout"]), 1);
        assert_eq!(Solution::count_pairs(vec_str!["ab", "aa", "za", "aa"]), 2);
    }
}
