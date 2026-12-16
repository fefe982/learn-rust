// https://leetcode.com/problems/merge-adjacent-equal-elements/
// 3834. Merge Adjacent Equal Elements
pub struct Solution;
impl Solution {
    pub fn merge_adjacent(nums: Vec<i32>) -> Vec<i64> {
        let mut ans = Vec::with_capacity(nums.len());
        for n in nums {
            let mut n = n as i64;
            while let Some(&l) = ans.last() {
                if l == n {
                    ans.pop();
                    n += l;
                } else {
                    break;
                }
            }
            ans.push(n);
        }
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merge_adjacent() {
        assert_eq!(Solution::merge_adjacent(vec![3, 1, 1, 2]), vec![3, 4]);
        assert_eq!(Solution::merge_adjacent(vec![2, 2, 4]), vec![8]);
        assert_eq!(Solution::merge_adjacent(vec![3, 7, 5]), vec![3, 7, 5]);
    }
}
