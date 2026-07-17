
struct Meeting {
    start: usize,
    end: usize,
    allocated: bool,
}

fn main() {
    let m1 = Meeting {
        start: 1,
        end: 4,
        allocated: false,
    };
    let m2 = Meeting {
        start: 2,
        end: 5,
        allocated: false,
    };
    let m3 = Meeting {
        start: 1,
        end: 9,
        allocated: false,
    };

    let meetings = vec![m1, m2, m3];

    let mut meetings_allocate = MeetingsAllocate {
        meetings,
        no_of_rooms_required: 0,
    };

    let rooms = meetings_allocate.allocate_meeting_rooms();
    println!("Rooms required: {}", rooms.unwrap());
}

struct MeetingsAllocate {
    meetings: Vec<Meeting>,
    no_of_rooms_required: usize,
}

impl MeetingsAllocate {
    fn allocate_meeting_rooms(&mut self) -> Result<usize, std::io::Error> {
        let mut room_count = 0;
        self.meetings.sort_by_key(|m| m.start);

        loop {
            let mut unallocated: Vec<&mut Meeting> = self
                .meetings
                .iter_mut()
                .filter(|m| !m.allocated)
                .collect();

            if unallocated.is_empty() {
                break;
            }

            unallocated[0].allocated = true;
            let mut current_end = unallocated[0].end;

            for i in 1..unallocated.len() {
                if unallocated[i].start >= current_end {
                    current_end = unallocated[i].end;
                    unallocated[i].allocated = true;
                }
            }

            room_count += 1;
        }

        self.no_of_rooms_required = room_count;
        Ok(self.no_of_rooms_required)
    }
}
