pub fn quick_sort(input: &mut [&str], out: &mut [usize])  {
    if input.len()<=2 {
        return
    }

    let (p, mut swaps) = seperate(input, 0, input.len()-1, 0);
    (_, swaps) = seperate(input, 0, p, swaps);
    (_, swaps) = seperate(input, p, input.len()-1, swaps);
    println!("{:?}", swaps);
}

fn seperate(input: &mut [&str], low: usize, high: usize, mut swaps: usize) -> (usize, usize) {
    let pivot = input[low];
    let mut left = low;
    let mut right = high;

    loop {
        if input[left] < pivot {
            left+=1
        }

        if input[right] > pivot {
            right-=1
        }

        if left == right {
            return (right, swaps)
        }

        let temp = input[left];
        input[left] = input[right];
        input[right] = temp;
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
        let mut array = vec![
            
        ];
        jumble(&mut array);
        let t = Instant::now();
        quick_sort(&mut array, &mut []);
        println!("Took {:?}, Sorted: {}, array: {}", t.elapsed(), is_sorted(&mut array), array.len());
    }
    
    fn jumble(array: &mut [&str]) {
        let mut rng = rand::rng();
        array.shuffle(&mut rng);
    }

    fn is_sorted(array: &mut [&str]) -> bool {
        for i in 0..array.len()-1 {
            let a = array[i];
            let b = array[i+1];
            if a > b {
                return false
            }
        }
        true
    }
}

