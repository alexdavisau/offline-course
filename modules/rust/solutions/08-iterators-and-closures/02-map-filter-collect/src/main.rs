// Write doubled_evens and long_words here, above main.
fn doubled_evens(numbers: &[u32]) -> Vec<u32> {
    numbers.iter().filter(|n| **n % 2 == 0).map(|n| n * 2).collect()
}

fn long_words(words: &[&str], min: usize) -> Vec<String> {
    words.iter().filter(|w| w.len() >= min).map(|w| w.to_string()).collect()
}

fn main() {
    println!("{:?}", doubled_evens(&[1, 2, 3, 4, 10]));
    println!("{:?}", long_words(&["cup", "kettle", "tea", "teapot"], 4));
}
