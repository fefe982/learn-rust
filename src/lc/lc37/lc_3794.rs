// https://leetcode.com/problems/reverse-string-prefix/
// 3794. Reverse String Prefix
pub struct Solution;
impl Solution {
    pub fn reverse_prefix(s: String, k: i32) -> String {
        if k == 1 {
            return s;
        }
        let mut chars = s.chars().collect::<Vec<char>>();
        for i in 0..k as usize / 2 {
            chars.swap(i, (k - 1) as usize - i);
        }
        chars.iter().collect::<String>()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_solution() {
        assert_eq!(Solution::reverse_prefix("abcd".to_string(), 2), "bacd".to_string());
        assert_eq!(Solution::reverse_prefix("xyz".to_string(), 3), "zyx".to_string());
        assert_eq!(Solution::reverse_prefix("hey".to_string(), 1), "hey".to_string());
    }
}
