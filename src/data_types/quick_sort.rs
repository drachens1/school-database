
pub fn quick_sort(input: &mut [&str], out: &mut [usize], min: usize, max: usize, mut swaps: usize) -> usize {
    if min >= max {
        return swaps
    }

    let (p, next_swaps) = separate(input, min, max, swaps);
    swaps = next_swaps;
    swaps = quick_sort(input, out, min, p, swaps);
    swaps = quick_sort(input, out, p+1, max, swaps);
    
    swaps
}

fn separate(input: &mut [&str], low: usize, high: usize, mut swaps: usize) -> (usize, usize) {
    let pivot = input[low];
    let mut left = low;
    let mut right = high;

    loop {
        while input[left] < pivot {
            left+=1
        }

        while input[right] > pivot {
            right-=1
        }

        if left >= right {
            return (right, swaps)
        }

        input.swap(left, right);
        left+=1;
        right-=1;
        swaps+=1;
    }
}

#[cfg(test)]
mod test {
    use std::time::Instant;
    use rand::seq::SliceRandom;
    use crate::data_types::quick_sort::quick_sort;

    #[test]
    fn quick_test() {
        let mut array = vec![];
        jumble(&mut array);
        let t = Instant::now();
        let max = array.len()-1;
        let swaps = quick_sort(&mut array, &mut [], 0, max, 0);
        println!("S {}", swaps);
        println!("Took {:?}, Sorted: {:?}, array: {:?}", t.elapsed(), is_sorted(&mut array), array.len());
    }
    
    fn jumble(array: &mut [&str]) {
        let mut rng = rand::rng();
        array.shuffle(&mut rng);
    }

    fn is_sorted(array: &mut [&str]) -> (bool, usize) {
        for i in 0..array.len()-1 {
            let a = array[i];
            let b = array[i+1];
            if a > b {
                return (false, i)
            }
        }
        (true, 0)
    }
}
