// https://leetcode.com/problems/minimum-increase-to-maximize-special-indices/
// 3891. Minimum Increase to Maximize Special Indices
pub struct Solution;
impl Solution {
    pub fn min_increase(nums: Vec<i32>) -> i64 {
        if nums.len() % 2 == 1 {
            let mut s = 0;
            for i in (1..nums.len()).step_by(2) {
                s += (nums[i - 1].max(nums[i + 1]) + 1 - nums[i]).max(0) as i64;
            }
            return s;
        }
        let mut s = 0;
        let mut suf = vec![0; nums.len() + 1];
        for i in (2..nums.len()).step_by(2).rev() {
            s += (nums[i - 1].max(nums[i + 1]) + 1 - nums[i]).max(0) as i64;
            suf[i] = s;
        }
        s = 0;
        let mut m = suf[2];
        for i in (1..nums.len() - 1).step_by(2) {
            s += (nums[i - 1].max(nums[i + 1]) + 1 - nums[i]).max(0) as i64;
            m = m.min(s + suf[i + 3]);
        }
        m
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_increase() {
        assert_eq!(Solution::min_increase(vec![1, 2, 2]), 1);
        assert_eq!(Solution::min_increase(vec![2, 1, 1, 3]), 2);
        assert_eq!(Solution::min_increase(vec![5, 2, 1, 4, 3]), 4);
    }
}
