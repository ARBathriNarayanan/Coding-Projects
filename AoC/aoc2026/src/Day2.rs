use std::fs;

fn main() {
    let data = fs::read_to_string("inputs/day02.txt") .expect("Error");
    let mut d=0isize;
    let mut count=[0isize;6];
    let mut io=0isize;
    for l in data.lines(){
        for c in l.chars()
        {
        let i=match c{
        'r' => 0isize,
        'o' => 1isize,
        'y' => 2isize,
        'g' => 3isize,
        'b' => 4isize,
        'v' => 5isize,
        _=>panic!("Error")
        };
        count[i as usize]+=1;
        d=d+dist(io,i);
        io=i;
        }
    }
    println!("{}",d);
    let mut dmax=6*count[0];
    count[0]=0;
    let mut di=0isize;
    let mut ip=0isize;
    while count.iter().any(|&x| x > 0) {
    let mut imax=0isize;//
    let mut dmaxi=-1isize;
    for i in 0..6{
        if count[i as usize]!=0{
            di=dist(ip,i as isize);
            if di>dmaxi{
                dmaxi=di;
                imax=i as isize;
            };
        };
    };
    dmax=dmax+dist(ip,imax);
    ip=imax;
    count[ip as usize]-=1;
    };
    println!("{}",dmax)
}

fn dist(x:isize,y:isize) -> isize{
    if x==y {
        6
    }
    else{
    (y-x+6) % 6
    }
}

