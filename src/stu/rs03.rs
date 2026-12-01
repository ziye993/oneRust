use std::collections::HashMap;

// use std::io;
// 给定一组整数，使用 vector 并返回这个列表的中位数（排列数组后位于中间的值）和众数（出现次数最多的值；在这里哈希 map 会很有帮助）。
fn main() {
    let ver = vec![
        1, 3, 6, 2, 2, 7, 0, 4, 1, 1, 1, 1, 5, 1, 2, 9, 8, 6, 7, 1, 9, 0, 4, 3, 2,
    ];
    let sort_ver = sort(&ver[..]);
    let z_index = sort_ver.len() as f64 / 2f64;
    let z_value = (&sort_ver[z_index.floor() as usize] + &sort_ver[z_index.ceil() as usize]) / 2;
    let mut max_count_map = HashMap::new();
    for ele in sort_ver {
        *max_count_map.entry(ele).or_insert(0) += 1;
    }
    struct Max_Count {
        max_key: i32,
        max_value: i32,
    }
    let mut max_count: Max_Count = Max_Count {
        max_key: 0,
        max_value: i32::MIN,
    };
    for ele in max_count_map {
        if ele.1 > max_count.max_value {
            max_count.max_key = ele.0;
            max_count.max_value = ele.1;
        }
    }

    println!("hashMap, 中位数：{}，众数：{}", z_value, max_count.max_key)
}

fn sort(v: &[i32]) -> Vec<i32> {
    let sort_vec = ver_sort(&v);
    println!("{:?}", sort_vec);
    sort_vec
}

fn ver_sort(v: &[i32]) -> Vec<i32> {
    let mut sort_ver: Vec<i32> = vec![];
    let mut new_v: Vec<i32> = v.to_vec();
    for _ in (0..v.len()).rev() {
        let mut max = i32::MIN;
        let mut max_index: usize = 0;
        for (i, item) in new_v.iter().enumerate() {
            if *item > max {
                max = *item;
                max_index = i;
            }
        }
        sort_ver.push(max);
        new_v.remove(max_index as usize);
    }

    sort_ver
}
