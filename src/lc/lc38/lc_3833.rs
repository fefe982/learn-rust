// https://leetcode.com/problems/count-dominant-indices/
// 3833. Count Dominant Indices
pub struct Solution;
impl Solution {
    pub fn dominant_indices(nums: Vec<i32>) -> i32 {
        let mut s = 0;
        let mut c = 0;
        for i in (0..nums.len() - 1).rev() {
            s += nums[i + 1];
            if nums[i] * (nums.len() - 1 - i) as i32 > s {
                c += 1;
            }
        }
        c
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dominant_indices() {
        assert_eq!(Solution::dominant_indices(vec![5, 4, 3]), 2);
        assert_eq!(Solution::dominant_indices(vec![4, 1, 2]), 1);
    }
}
