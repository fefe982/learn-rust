// https://leetcode.com/problems/longest-almost-palindromic-substring/
// 3844. Longest Almost-Palindromic Substring
pub struct Solution;
impl Solution {
    pub fn almost_palindromic(s: String) -> i32 {
        let s = s.as_bytes();
        let expand = |mut l: i32, mut r: i32| -> (i32, i32) {
            while l >= 0 && r < s.len() as i32 && s[l as usize] == s[r as usize] {
                l -= 1;
                r += 1;
            }
            (l, r)
        };
        let mut ans = 0;
        for i in 0..s.len() {
            for (l, r) in [(i as i32, i as i32), (i as i32, i as i32 + 1)] {
                let (l0, r0) = expand(l, r);
                ans = ans.max(r0 - l0);
                let (l1, r1) = expand(l0 - 1, r0);
                ans = ans.max(r1 - l1 - 1);
                let (l2, r2) = expand(l0, r0 + 1);
                ans = ans.max(r2 - l2 - 1);
                if ans >= s.len() as i32 {
                    return ans;
                }
            }
        }
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn longest_almost_palindromic() {
        assert_eq!(Solution::almost_palindromic("abca".to_string()), 4);
        assert_eq!(Solution::almost_palindromic("abba".to_string()), 4);
        assert_eq!(Solution::almost_palindromic("zzabba".to_string()), 5);
    }
}
