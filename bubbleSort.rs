fn main() {
    let out = merge_sort([3, 1, 4, 1, 5, 9, 2, 6].to_vec());
    println!("{:?}", out);
}
fn merge_sort(arr: Vec<i32>)-> Vec<i32> {
   if arr.len() <= 1 {
       return arr.to_vec();
   }
   let middle = arr.len() / 2;
   let left = merge_sort(arr[..middle].to_vec());
   let right = merge_sort(arr[middle..].to_vec());
   merge(left,right)
}

fn merge(left: Vec<i32>, right: Vec<i32>) -> Vec<i32> {
    let mut result = Vec::with_capacity(left.len() + right.len());
    let mut i = 0;
    let mut j = 0;
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            result.push(left[i]);
            i += 1;
        }
        else{
            result.push(right[j]);
            j += 1;
        }
    }

    while i < left.len() {
        result.push(left[i]);
        i += 1;
    }
    while j < right.len() {
        result.push(right[j]);
        j += 1;
    }

    result
}