// https://leetcode.com/problems/first-unique-even-element/
// 3866. First Unique Even Element
pub struct Solution;
impl Solution {
    pub fn first_unique_even(nums: Vec<i32>) -> i32 {
        let mut freq = vec![0; 51];
        for &n in &nums {
            if n % 2 == 0 {
                freq[n as usize / 2] += 1;
            }
        }
        for n in nums {
            if n % 2 == 0 && freq[n as usize / 2] == 1 {
                return n;
            }
        }
        -1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_unique_even() {
        assert_eq!(Solution::first_unique_even(vec![3, 4, 2, 5, 4, 6]), 2);
        assert_eq!(Solution::first_unique_even(vec![4, 4]), -1);
    }
}
