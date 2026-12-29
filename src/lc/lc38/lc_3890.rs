// https://leetcode.com/problems/integers-with-multiple-sum-of-two-cubes/
// 3890. Integers With Multiple Sum of Two Cubes
pub struct Solution;
impl Solution {
    pub fn find_good_integers(n: i32) -> Vec<i32> {
        let mut m = std::collections::HashMap::new();
        for i in 1..=n {
            let i3 = i * i * i;
            if i3 > n {
                break;
            }
            for j in i..=n {
                let j3 = j * j * j;
                if i3 + j3 > n {
                    break;
                }
                *m.entry(i3 + j3).or_insert(0) += 1;
            }
        }
        let mut v: Vec<i32> = m
            .into_iter()
            .filter_map(|(k, v)| if v > 1 { Some(k) } else { None })
            .collect();
        v.sort();
        v
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn find_good_integers() {
        assert_eq!(Solution::find_good_integers(4104), vec![1729, 4104]);
        assert_eq!(Solution::find_good_integers(578), vec![]);
    }
}
