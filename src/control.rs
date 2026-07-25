pub fn run_control_examples() {
    println!("-- control examples --");

    // if
    let x = 5;
    if x < 10 {
        println!("if: x < 10 (x = {})", x);
    }

    // if-else
    let y = 6;
    if y % 2 == 0 {
        println!("if-else: y is even (y = {})", y);
    } else {
        println!("if-else: y is odd (y = {})", y);
    }

    // for
    let nums = vec![1, 2, 3, 4];
    for n in nums.iter() {
        println!("for: n = {}", n);
    }

    // match (similar to switch)
    let code = 2;
    match code {
        1 => println!("match: one"),
        2 => println!("match: two"),
        _ => println!("match: other"),
    }

    // arrays: fixed-size, stack-allocated
    let arr: [i32; 3] = [10, 20, 30];
    println!("array: first = {}, len = {}", arr[0], arr.len());
    for i in 0..arr.len() {
        println!("array by index: arr[{}] = {}", i, arr[i]);
    }

    // slices: borrowed views into arrays or Vecs
    let slice_all: &[i32] = &arr[..];
    println!("slice from array: len = {}", slice_all.len());
    for v in slice_all {
        println!("slice value: {}", v);
    }

    let v = vec![4, 5, 6, 7];
    let mid_slice = &v[1..3]; // &[i32]
    println!("slice from vec: {:?}", mid_slice);

    // pass a slice to a function
    println!("sum slice_all = {}", sum_slice(slice_all));
    println!("sum mid_slice = {}", sum_slice(mid_slice));
}

fn sum_slice(s: &[i32]) -> i32 {
    s.iter().sum()
}
