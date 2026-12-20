// https://leetcode.com/problems/sum-of-subarray-extremum-ratios-iv/
// 4151. Sum of Subarray Extremum Ratios IV
pub struct Solution;
impl Solution {
    pub fn extremum_ratio_sum(nums: Vec<i32>) -> i64 {
        let n = nums.len();
        if n == 0 {
            return 0;
        }

        let mut left = vec![-1_i32; n];
        let mut right = vec![n as i32; n];
        let mut stack: Vec<usize> = Vec::new();

        for i in 0..n {
            while let Some(&j) = stack.last() {
                if nums[j] >= nums[i] {
                    stack.pop();
                    right[j] = i as i32;
                } else {
                    break;
                }
            }
            left[i] = stack.last().map_or(-1, |&j| j as i32);
            stack.push(i);
        }

        let mut size = 1;
        while size < n {
            size *= 2;
        }
        let mut tree = vec![0_i32; 2 * size];
        for i in 0..n {
            tree[size + i] = nums[i];
        }
        for i in (1..size).rev() {
            tree[i] = tree[2 * i].max(tree[2 * i + 1]);
        }

        fn find_first(
            tree: &[i32],
            node: usize,
            node_left: usize,
            node_right: usize,
            range_left: usize,
            range_right: usize,
            threshold: i32,
        ) -> i32 {
            if range_left > node_right || range_right < node_left || tree[node] < threshold {
                return -1;
            }
            if node_left == node_right {
                return node_left as i32;
            }

            let middle = (node_left + node_right) / 2;
            let found = find_first(tree, 2 * node, node_left, middle, range_left, range_right, threshold);
            if found >= 0 {
                found
            } else {
                find_first(
                    tree,
                    2 * node + 1,
                    middle + 1,
                    node_right,
                    range_left,
                    range_right,
                    threshold,
                )
            }
        }

        fn find_last(
            tree: &[i32],
            node: usize,
            node_left: usize,
            node_right: usize,
            range_left: usize,
            range_right: usize,
            threshold: i32,
        ) -> i32 {
            if range_left > node_right || range_right < node_left || tree[node] < threshold {
                return -1;
            }
            if node_left == node_right {
                return node_left as i32;
            }

            let middle = (node_left + node_right) / 2;
            let found = find_last(
                tree,
                2 * node + 1,
                middle + 1,
                node_right,
                range_left,
                range_right,
                threshold,
            );
            if found >= 0 {
                found
            } else {
                find_last(tree, 2 * node, node_left, middle, range_left, range_right, threshold)
            }
        }

        let maximum = *nums.iter().max().unwrap();
        let mut answer = 0_i64;

        for i in 0..n {
            let left_boundary = left[i];
            let right_boundary = right[i];
            let total = (i as i32 - left_boundary) as i64 * (right_boundary - i as i32) as i64;
            let limit = maximum as i64 / nums[i] as i64;
            answer += total * limit;

            for k in 2..=limit {
                let threshold = (k * nums[i] as i64) as i32;

                let p_range_left = (left_boundary + 1) as usize;
                let p = if p_range_left <= i {
                    find_last(&tree, 1, 0, size - 1, p_range_left, i, threshold)
                } else {
                    -1
                };
                let p = if p < 0 { left_boundary } else { p };

                let q_range_right = (right_boundary - 1) as usize;
                let q = if i <= q_range_right {
                    find_first(&tree, 1, 0, size - 1, i, q_range_right, threshold)
                } else {
                    -1
                };
                let q = if q < 0 { right_boundary } else { q };

                answer -= (i as i32 - p) as i64 * (q - i as i32) as i64;
            }
        }

        answer
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extremum_ratio_sum() {
        assert_eq!(Solution::extremum_ratio_sum(vec![2, 3, 1]), 10);
        assert_eq!(Solution::extremum_ratio_sum(vec![2, 5, 3]), 8);
        assert_eq!(Solution::extremum_ratio_sum(vec![2, 10]), 7);
        assert_eq!(Solution::extremum_ratio_sum(vec![1]), 1);
    }
}
