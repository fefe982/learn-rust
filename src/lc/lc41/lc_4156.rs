// https://leetcode.com/problems/number-of-subarrays-with-bitwise-and-equal-to-gcd-ii/
// 4156. Number of Subarrays With Bitwise AND Equal to GCD II
pub struct Solution;
impl Solution {
    fn add(val: &mut Vec<i64>, sum: &mut Vec<i64>, i: usize, v: i32) {
        let v = v as i64;
        let sv = v * i as i64;
        let mut i = i;
        while i < val.len() {
            sum[i] += sv;
            val[i] += v;
            i += i & (!i + 1);
        }
    }
    fn add_range(val: &mut Vec<i64>, sum: &mut Vec<i64>, l: usize, r: usize, v: i32) {
        Self::add(val, sum, l, v);
        Self::add(val, sum, r + 1, -v);
    }
    fn query(val: &Vec<i64>, sum: &Vec<i64>, i: usize) -> i64 {
        let i0 = i as i64 + 1;
        let mut i = i;
        let mut res = 0;
        while i > 0 {
            res += val[i] * i0 - sum[i];
            i -= i & (!i + 1);
        }
        res
    }
    fn query_range(val: &Vec<i64>, sum: &Vec<i64>, l: usize, r: usize) -> i64 {
        Self::query(val, sum, r) - Self::query(val, sum, l - 1)
    }
    fn gcd(i: i32, j: i32) -> i32 {
        if j == 0 {
            i
        } else {
            Self::gcd(j, i % j)
        }
    }
    pub fn count_subarrays(nums: Vec<i32>, queries: Vec<Vec<i32>>) -> Vec<i64> {
        let n = nums.len();
        let mut val = vec![0; n + 1];
        let mut sum = vec![0; n + 1];
        let mut groups = vec![vec![]; n];
        let nq = queries.len();
        let mut res = vec![0; nq];
        for (i, q) in queries.into_iter().enumerate() {
            let (l, r) = (q[0] as usize, q[1] as usize);
            groups[r].push((l, r, i));
        }
        let mut d: Vec<(i32, i32, usize)> = vec![];
        for (i, v) in nums.into_iter().enumerate() {
            for dd in d.iter_mut() {
                dd.0 &= v;
                dd.1 = Self::gcd(dd.1, v);
            }
            d.push((v, v, i));
            let mut idx = 1;
            for j in 1..d.len() {
                if d[j].1 != d[j - 1].1 || d[j].0 != d[j - 1].0 {
                    d[idx] = d[j];
                    idx += 1;
                }
            }
            d.truncate(idx);
            for k in 0..d.len() {
                let (and_v, gcd_v, l) = d[k];
                if and_v == gcd_v {
                    let r = if k + 1 < d.len() { d[k + 1].2 - 1 } else { i };
                    Self::add_range(&mut val, &mut sum, l + 1, r + 1, 1);
                }
            }
            for &(l, r, ig) in groups[i].iter() {
                res[ig] = Self::query_range(&val, &sum, l + 1, r + 1);
            }
        }
        res
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn count_subarrays() {
        assert_eq!(
            Solution::count_subarrays(vec![2, 6, 3], vec_vec![[0, 2], [1, 2], [0, 1]]),
            vec![4, 2, 3]
        );
        assert_eq!(
            Solution::count_subarrays(vec![1, 3, 7], vec_vec![[0, 2], [1, 2]]),
            vec![5, 2]
        );
        assert_eq!(
            Solution::count_subarrays(vec![4, 4, 4], vec_vec![[0, 2], [1, 1], [1, 2]]),
            vec![6, 1, 3]
        );
    }
}
