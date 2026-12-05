// https://leetcode.com/problems/longest-mirror-subsequence/
// 4133. Longest Mirror Subsequence
pub struct Solution;
impl Solution {
    pub fn longest_mirror_subsequence(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let useful_count = n / 2;
        let max_count = useful_count + 1;
        const OFFSET: i32 = 1000;
        const SUM_COUNT: usize = 2001;

        let mut prefix = vec![vec![vec![false; SUM_COUNT]; max_count]; n + 1];
        prefix[0][0][OFFSET as usize] = true;

        for i in 0..n {
            for count in 0..=useful_count.min(i) {
                for sum_index in 0..SUM_COUNT {
                    if prefix[i][count][sum_index] {
                        prefix[i + 1][count][sum_index] = true;

                        let sum = sum_index as i32 - OFFSET;
                        let next_sum = sum + nums[i];
                        let next_index = (next_sum + OFFSET) as usize;
                        if count + 1 <= useful_count {
                            prefix[i + 1][count + 1][next_index] = true;
                        }
                    }
                }
            }
        }

        let mut suffix = vec![vec![vec![false; SUM_COUNT]; max_count]; n + 1];
        suffix[n][0][OFFSET as usize] = true;

        for i in (0..n).rev() {
            for count in 0..=useful_count.min(n - i) {
                for sum_index in 0..SUM_COUNT {
                    if suffix[i + 1][count][sum_index] {
                        suffix[i][count][sum_index] = true;

                        let sum = sum_index as i32 - OFFSET;
                        let next_sum = sum + nums[i];
                        let next_index = (next_sum + OFFSET) as usize;
                        if count + 1 <= useful_count {
                            suffix[i][count + 1][next_index] = true;
                        }
                    }
                }
            }
        }

        let mut answer = 1;

        for split in 0..=n {
            for count in 1..=n / 2 {
                for sum_index in 0..SUM_COUNT {
                    if prefix[split][count][sum_index] && suffix[split][count][sum_index] {
                        answer = answer.max(2 * count as i32);
                    }
                }
            }
        }

        for middle in 0..n {
            for count in 1..=n / 2 {
                for sum_index in 0..SUM_COUNT {
                    if prefix[middle][count][sum_index] && suffix[middle + 1][count][sum_index] {
                        answer = answer.max(2 * count as i32 + 1);
                    }
                }
            }
        }

        answer
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn longest_mirror_subsequence() {
        assert_eq!(Solution::longest_mirror_subsequence(vec![4, -5, 9, 2, 3, -4]), 5);
        assert_eq!(Solution::longest_mirror_subsequence(vec![1, 2, 1, 2]), 4);
        assert_eq!(Solution::longest_mirror_subsequence(vec![1, 2, 3]), 1);
        assert_eq!(Solution::longest_mirror_subsequence(vec![1, -1, 1, -1]), 4);
        assert_eq!(Solution::longest_mirror_subsequence(vec![1, 5, 1]), 3);
        assert_eq!(Solution::longest_mirror_subsequence(vec![0]), 1);
    }
}
