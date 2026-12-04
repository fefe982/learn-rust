// https://leetcode.com/problems/word-squares-ii/
// 3799. Word Squares II
pub struct Solution;
impl Solution {
    fn next_permutation_k<T: Ord>(a: &mut [T], k: usize) -> bool {
        let n = a.len();
        assert!(k <= n);
        if k == 0 {
            return false;
        }
        for i in (0..k).rev() {
            let mut best: Option<usize> = None;
            for j in (i + 1)..n {
                if a[j] > a[i] {
                    match best {
                        None => best = Some(j),
                        Some(b) if a[j] < a[b] => best = Some(j),
                        _ => {}
                    }
                }
            }
            if let Some(j) = best {
                a.swap(i, j);
                a[i + 1..].sort();
                return true;
            }
        }
        false
    }
    pub fn word_squares(words: Vec<String>) -> Vec<Vec<String>> {
        let mut words = words;
        words.sort_unstable();
        let mut res = vec![];
        loop {
            let top = &words[0].as_bytes();
            let left = &words[1].as_bytes();
            let right = &words[2].as_bytes();
            let bottom = &words[3].as_bytes();
            if top[0] == left[0] && top[3] == right[0] && bottom[0] == left[3] && bottom[3] == right[3] {
                res.push(vec![
                    words[0].clone(),
                    words[1].clone(),
                    words[2].clone(),
                    words[3].clone(),
                ]);
            }
            if !Self::next_permutation_k(&mut words, 4) {
                break;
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
    fn word_squares_ii() {
        assert_eq!(
            Solution::word_squares(vec_str!["akka", "aoov", "lvmm", "xvvv", "ahhx", "cvli"]),
            vec_vec_str![["ahhx", "akka", "xvvv", "aoov"], ["akka", "ahhx", "aoov", "xvvv"]]
        );
        assert_eq!(
            Solution::word_squares(vec_str!["able", "area", "echo", "also"]),
            vec_vec_str![["able", "area", "echo", "also"], ["area", "able", "also", "echo"]]
        );
        assert_eq!(
            Solution::word_squares(vec_str!["code", "cafe", "eden", "edge"]),
            Vec::<Vec<String>>::new()
        );
    }
}
