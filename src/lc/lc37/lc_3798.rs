// https://leetcode.com/problems/largest-even-number/
// 3798. Largest Even Number
pub struct Solution;
impl Solution {
    pub fn largest_even(s: String) -> String {
        let mut s = s.chars().collect::<Vec<_>>();
        while let Some(&c) = s.last() {
            if c as u8 % 2 == 1 {
                s.pop();
            } else {
                break;
            }
        }
        s.into_iter().collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn largest_even() {
        assert_eq!(Solution::largest_even("1112".to_string()), "1112");
        assert_eq!(Solution::largest_even("221".to_string()), "22");
        assert_eq!(Solution::largest_even("1".to_string()), "");
    }
}
