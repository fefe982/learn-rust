// https://leetcode.com/problems/maximum-score-after-binary-swaps/
// 3781. Maximum Score After Binary Swaps
pub struct Solution;
impl Solution {
    pub fn maximum_score(nums: Vec<i32>, s: String) -> i64 {
        let mut sum = 0;
        let mut h = std::collections::BinaryHeap::new();
        for (&n, c) in nums.iter().zip(s.chars()) {
            h.push(n);
            if c == '1' {
                sum += h.pop().unwrap() as i64;
            }
        }
        sum
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maximum_score() {
        assert_eq!(Solution::maximum_score(vec![2, 1, 5, 2, 3], "01010".to_string()), 7);
        assert_eq!(Solution::maximum_score(vec![4, 7, 2, 9], "0000".to_string()), 0);
    }
}
