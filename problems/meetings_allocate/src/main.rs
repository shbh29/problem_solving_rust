use std::{cmp::Reverse, collections::BinaryHeap};

struct Meeting {
    start: usize,
    end: usize,
    allocated: bool,
}
fn main() {
    // how can I have a default value in struct of rust?
    let mut meetings = vec![
        Meeting { start: 1, end: 4, allocated: false},
        Meeting { start: 2, end: 5, allocated: false},
        Meeting { start: 7, end: 9, allocated: false},
    ];

    meetings.sort_unstable_by_key(|m|m.start);

    let mut bh: BinaryHeap<Reverse<usize>> = BinaryHeap::new();

    for m in meetings.iter() {
        if let Some(&Reverse(earliest_meeting_end)) = bh.peek() {
            if (earliest_meeting_end <= m.start) {
                bh.pop();
            }
        }
        bh.push(Reverse(m.end));
    }

    println!("room count: {}", bh.len());

    // let mut room_count = 0;
    // loop {
    //     let mut unallocated: Vec<&mut Meeting> = meetings.iter_mut().filter(|m|!m.allocated).collect();
    //     if unallocated.is_empty() { break;}

    //     let first: &mut &mut Meeting = unallocated.first_mut().expect("msg");
    //     first.allocated = true;
    //     let ce = first.end;

    //     for i in 1..unallocated.len() {
    //         if ce <= unallocated[i].start { unallocated[i].allocated = true; }
    //     }

    //     room_count+=1;
    // }

    // println!("room count: {room_count}");

}