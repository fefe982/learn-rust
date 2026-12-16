// https://leetcode.com/problems/longest-arithmetic-sequence-after-changing-at-most-one-element/
// 3872. Longest Arithmetic Sequence After Changing At Most One Element
pub struct Solution;
impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let mut pre = Vec::with_capacity(nums.len());
        pre.push((1, 0));
        let mut max = 2;
        let mut last_diff = 0;
        let mut last_len = 1;
        for i in 1..nums.len() {
            if nums[i] - nums[i - 1] == last_diff {
                last_len += 1;
                max = max.max(last_len);
            } else {
                last_len = 2;
                last_diff = nums[i] - nums[i - 1];
            }
            pre.push((last_len, last_diff));
        }
        let mut last_diff = 0;
        let mut last_len = 1;
        let mut suf = vec![(0, 0); nums.len()];
        for i in (0..nums.len() - 1).rev() {
            if nums[i + 1] - nums[i] == last_diff {
                last_len += 1;
            } else {
                last_len = 2;
                last_diff = nums[i + 1] - nums[i];
            }
            suf[i] = (last_len, last_diff);
        }
        if max < nums.len() as i32 {
            max += 1;
        }
        for i in 1..nums.len() - 1 {
            if pre[i - 1].1 == suf[i + 1].1 && nums[i + 1] - nums[i - 1] == pre[i - 1].1 * 2 {
                max = max.max(pre[i - 1].0 + suf[i + 1].0 + 1);
            }
            if nums[i + 1] - nums[i - 1] == suf[i + 1].1 * 2 {
                max = max.max(suf[i + 1].0 + 2);
            }
            if nums[i + 1] - nums[i - 1] == pre[i - 1].1 * 2 {
                max = max.max(pre[i - 1].0 + 2);
            }
        }
        max
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn longest_arithmetic() {
        assert_eq!(Solution::longest_arithmetic(vec![9, 7, 5, 10, 1]), 5);
        assert_eq!(Solution::longest_arithmetic(vec![1, 2, 6, 7]), 3);
    }
}
