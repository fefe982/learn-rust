// https://leetcode.com/problems/maximum-score-of-a-split/
// 3788. Maximum Score of a Split
pub struct Solution;
impl Solution {
    pub fn maximum_score(nums: Vec<i32>) -> i64 {
        let mut min = nums.clone();
        for i in (0..nums.len() - 1).rev() {
            min[i] = min[i].min(min[i + 1]);
        }
        let mut sum = 0;
        let mut ans = i64::MIN;
        for i in 0..nums.len() - 1 {
            sum += nums[i] as i64;
            ans = ans.max(sum - min[i + 1] as i64);
        }
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maximum_score() {
        assert_eq!(Solution::maximum_score(vec![10, -1, 3, -4, -5]), 17);
        assert_eq!(Solution::maximum_score(vec![-7, -5, 3]), -2);
        assert_eq!(Solution::maximum_score(vec![1, 1]), 0);
    }
}
