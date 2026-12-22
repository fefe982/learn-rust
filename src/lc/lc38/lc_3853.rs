// https://leetcode.com/problems/merge-close-characters/
// 3853. Merge Close Characters
pub struct Solution;
impl Solution {
    pub fn merge_characters(s: String, k: i32) -> String {
        let mut last = vec![0; 26];
        let mut ans = "".to_string();
        let mut i = 1;
        for c in s.chars() {
            let ic = (c as u8 - b'a') as usize;
            if last[ic] == 0 || i - last[ic] > k {
                ans.push(c);
                last[ic] = i;
                i += 1;
            }
        }
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merge_characters() {
        assert_eq!(Solution::merge_characters("abca".to_string(), 3), "abc".to_string());
        assert_eq!(Solution::merge_characters("aabca".to_string(), 2), "abca".to_string());
        assert_eq!(
            Solution::merge_characters("yybyzybz".to_string(), 2),
            "ybzybz".to_string()
        );
    }
}
