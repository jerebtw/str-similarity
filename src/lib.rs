use std::cmp::{self, min};

pub struct MatchResult {
  pub score: f64,
  pub string: String,
}

pub struct BestMatchResult {
  pub best_result_index: usize,
  pub result: Vec<MatchResult>,
}

#[inline]
pub fn compare_two_strings(first: &str, second: &str) -> f64 {
  // Compare characters, not bytes, so multi-byte characters count as one.
  let first: Vec<char> = first.chars().collect();
  let second: Vec<char> = second.chars().collect();
  let first_len = first.len();
  let second_len = second.len();

  if first_len == 0 && second_len == 0 {
    return 1.0;
  }
  if first_len == 0 || second_len == 0 {
    return 0.0;
  }

  let mut d = vec![0; (first_len + 1) * (second_len + 1)];

  for i in 0..=first_len {
    d[i * (second_len + 1)] = i;
  }
  for (j, cell) in d.iter_mut().take(second_len + 1).enumerate() {
    *cell = j;
  }

  for i in 1..=first_len {
    for j in 1..=second_len {
      let cost = if first[i - 1] == second[j - 1] { 0 } else { 1 };
      d[i * (second_len + 1) + j] = min(
        d[(i - 1) * (second_len + 1) + j] + 1,
        min(
          d[i * (second_len + 1) + j - 1] + 1,
          d[(i - 1) * (second_len + 1) + j - 1] + cost,
        ),
      );
      if i > 1 && j > 1 && first[i - 1] == second[j - 2] && first[i - 2] == second[j - 1] {
        d[i * (second_len + 1) + j] = min(
          d[i * (second_len + 1) + j],
          d[(i - 2) * (second_len + 1) + j - 2] + 1,
        );
      }
    }
  }

  1.0
    - (d[first_len * (second_len + 1) + second_len] as f64) / cmp::max(first_len, second_len) as f64
}

/// Scores `string` against every item in `arr` and finds the best match.
///
/// Returns `None` if `arr` is empty. The first item wins a tie.
#[inline]
pub fn find_best_match(string: &str, arr: Vec<&str>) -> Option<BestMatchResult> {
  if arr.is_empty() {
    return None;
  }

  let mut result: Vec<MatchResult> = vec![];
  let mut best_result_index: usize = 0;

  for (index, item) in arr.iter().enumerate() {
    let score = compare_two_strings(string, item);

    result.push(MatchResult {
      score,
      string: item.to_string(),
    });

    if score > result[best_result_index].score {
      best_result_index = index;
    }
  }

  Some(BestMatchResult {
    best_result_index,
    result,
  })
}

#[cfg(test)]
mod tests {
  use super::{compare_two_strings, find_best_match};

  #[test]
  fn check_compare() {
    let result: f64 = compare_two_strings("", "");
    assert_eq!(result, 1.0);
    let result: f64 = compare_two_strings("Night", "");
    assert_eq!(result, 0.0);
    let result: f64 = compare_two_strings("", "Nacht");
    assert_eq!(result, 0.0);
    let result: f64 = compare_two_strings("Night", "Nacht");
    assert_eq!(result, 0.6);
    let result: f64 = compare_two_strings("Night Night Night", "Night Night Night");
    assert_eq!(result, 1.0);
    let result: f64 = compare_two_strings("Night Night Night", "Nacht Nacht Nacht");
    assert_eq!(result, 0.6470588235294117);
  }

  #[test]
  fn check_compare_non_ascii() {
    assert_eq!(compare_two_strings("é", "ü"), 0.0);
    assert_eq!(compare_two_strings("日本", "中国"), 0.0);
    assert_eq!(compare_two_strings("😀", "🚀"), 0.0);
    assert_eq!(compare_two_strings("日本", "日本"), 1.0);
    assert_eq!(compare_two_strings("café", "cafe"), 0.75);
    // Swapping two adjacent characters is a single edit
    assert_eq!(compare_two_strings("日本", "本日"), 0.5);
  }

  #[test]
  fn check_best_match_non_ascii() {
    let result = find_best_match("日本", vec!["中国", "日本"]).unwrap();
    assert_eq!(result.best_result_index, 1);
  }

  #[test]
  fn check_best_match_empty() {
    assert!(find_best_match("Night", vec![]).is_none());
  }

  #[test]
  fn check_best_match() {
    let result = find_best_match("Night", vec!["Nacht", "Night", "Nacht"]).unwrap();
    assert_eq!(result.result.len(), 3);
    assert_eq!(result.result[0].score, 0.6);
    assert_eq!(result.result[1].score, 1.0);
    assert_eq!(result.result[2].score, 0.6);
    assert_eq!(result.best_result_index, 1);
    let result = find_best_match(
      "Night Night Night",
      vec!["Nacht Nacht Nacht", "Night Night Night", "Night"],
    )
    .unwrap();
    assert_eq!(result.result.len(), 3);
    assert_eq!(result.result[0].score, 0.6470588235294117);
    assert_eq!(result.result[1].score, 1.0);
    assert_eq!(result.result[2].score, 0.2941176470588235);
    assert_eq!(result.best_result_index, 1);
  }
}
