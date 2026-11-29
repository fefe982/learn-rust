// https://leetcode.com/problems/weighted-range-sum-queries/
// 4128. Weighted Range Sum Queries
pub struct Solution;
impl Solution {
    fn set(v: &mut Vec<i64>, vi: usize, vs: usize, ve: usize, i: usize, val: i64) {
        if vs + 1 == ve {
            v[vi] = val;
            return;
        }
        let mid = (vs + ve) / 2;
        if i < mid {
            Self::set(v, vi * 2 + 1, vs, mid, i, val);
        } else {
            Self::set(v, vi * 2 + 2, mid, ve, i, val);
        }
        v[vi] = v[vi * 2 + 1] + v[vi * 2 + 2];
    }
    fn sum(v: &mut Vec<i64>, vi: usize, vs: usize, ve: usize, s: usize, e: usize) -> i64 {
        if s <= vs && ve <= e {
            return v[vi];
        }
        if e <= vs || ve <= s {
            return 0;
        }
        let mid = (vs + ve) / 2;
        Self::sum(v, vi * 2 + 1, vs, mid, s, e) + Self::sum(v, vi * 2 + 2, mid, ve, s, e)
    }
    pub fn range_weighted_sum(nums: Vec<i32>, queries: Vec<Vec<i32>>) -> Vec<i64> {
        let l = nums.len();
        let ll = 2 << (usize::BITS - l.leading_zeros());
        let mut sum = vec![0; ll];
        let mut wsum = vec![0; ll];
        for (i, &n) in nums.iter().enumerate() {
            Self::set(&mut sum, 0, 0, l, i, n as i64);
            Self::set(&mut wsum, 0, 0, l, i, (i + 1) as i64 * n as i64);
        }
        let mut ans = Vec::with_capacity(queries.len());
        for q in queries {
            if q[0] == 1 {
                Self::set(&mut sum, 0, 0, l, q[1] as usize, q[2] as i64);
                Self::set(&mut wsum, 0, 0, l, q[1] as usize, (q[1] + 1) as i64 * q[2] as i64);
            } else {
                ans.push(
                    Self::sum(&mut wsum, 0, 0, l, q[1] as usize, q[2] as usize + 1)
                        - Self::sum(&mut sum, 0, 0, l, q[1] as usize, q[2] as usize + 1) * q[1] as i64,
                );
            }
        }
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn range_weighted_sum() {
        assert_eq!(
            Solution::range_weighted_sum(
                vec![1, 2, 3, 4, 5],
                vec_vec![[2, 0, 2], [1, 2, 6], [2, 1, 3], [2, 3, 4]]
            ),
            vec![14, 26, 14]
        );
        assert_eq!(
            Solution::range_weighted_sum(vec![10, 20], vec_vec![[1, 0, 5], [1, 1, 15]]),
            vec![]
        );
        assert_eq!(
            Solution::range_weighted_sum(
                vec![2, 3, 3, 6],
                vec_vec![[2, 0, 3], [2, 3, 3], [1, 3, 4], [2, 0, 3], [2, 1, 3]]
            ),
            vec![41, 6, 33, 21]
        );
    }
}
