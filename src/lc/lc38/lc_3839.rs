// https://leetcode.com/problems/number-of-prefix-connected-groups/
// 3839. Number of Prefix Connected Groups
pub struct Solution;
impl Solution {
    pub fn prefix_connected(words: Vec<String>, k: i32) -> i32 {
        let mut m = std::collections::HashMap::new();
        let k = k as usize;
        let mut ans = 0;
        for word in words {
            if word.len() < k {
                continue;
            }
            let s = word[0..k].to_string();
            let e = m.entry(s).or_insert(0);
            *e += 1;
            if *e == 2 {
                ans += 1;
            }
        }
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn prefix_connected() {
        assert_eq!(
            Solution::prefix_connected(vec_str!["apple", "apply", "banana", "bandit"], 2),
            2
        );
        assert_eq!(Solution::prefix_connected(vec_str!["car", "cat", "cartoon"], 3), 1);
        assert_eq!(
            Solution::prefix_connected(vec_str!["bat", "dog", "dog", "doggy", "bat"], 3),
            2
        );
    }
}
