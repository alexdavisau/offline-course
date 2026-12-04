fn main() {
    let mark = 72;
    // Pick the grade with if, store it in grade, then print it.
    let grade = if mark >= 85 {
        "distinction"
    } else if mark >= 65 {
        "credit"
    } else if mark >= 50 {
        "pass"
    } else {
        "fail"
    };
    println!("grade: {grade}");
}
