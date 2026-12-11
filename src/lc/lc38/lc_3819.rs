// https://leetcode.com/problems/rotate-non-negative-elements/
// 3819. Rotate Non-negative Elements
pub struct Solution;
impl Solution {
    pub fn rotate_elements(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut v = vec![];
        for i in 0..nums.len() {
            if nums[i] >= 0 {
                v.push((i, nums[i]));
            }
        }
        if v.len() < 2 || k as usize % v.len() == 0 {
            return nums;
        }
        let mut nums = nums;
        for i in 0..v.len() {
            nums[v[i].0] = v[(i + k as usize) % v.len()].1;
        }
        nums
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rotate_elements() {
        assert_eq!(Solution::rotate_elements(vec![1, -2, 3, -4], 3), vec![3, -2, 1, -4]);
        assert_eq!(Solution::rotate_elements(vec![-3, -2, 7], 1), vec![-3, -2, 7]);
        assert_eq!(Solution::rotate_elements(vec![5, 4, -9, 6], 2), vec![6, 5, -9, 4]);
    }
}
