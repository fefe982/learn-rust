// https://leetcode.com/problems/longest-strictly-increasing-subsequence-with-non-zero-bitwise-and/
// 3825. Longest Strictly Increasing Subsequence With Non-Zero Bitwise AND
pub struct Solution;
impl Solution {
    pub fn longest_subsequence(nums: Vec<i32>) -> i32 {
        let mut res = 0;
        for b in 0..=29 {
            let m = 1 << b;
            let mut v = vec![];
            for &n in &nums {
                if n & m == 0 {
                    continue;
                }
                let i = v.partition_point(|&x| x < n);
                if i == v.len() {
                    v.push(n);
                } else {
                    v[i] = n;
                }
            }
            res = res.max(v.len() as i32);
        }
        res
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn longest_subsequence() {
        assert_eq!(Solution::longest_subsequence(vec![5, 4, 7]), 2);
        assert_eq!(Solution::longest_subsequence(vec![2, 3, 6]), 3);
        assert_eq!(Solution::longest_subsequence(vec![0, 1]), 1);
    }
}
