fn main () {
    let pi = 3.14159265;
    let n = 47;
    let a = 42;
    println!("[{pi:.2}]");
    println!("[{pi:.6}]");
    println!("[{n:>1}]");
    println!("[{n:>2}]");
    println!("[{n:>3}]");
    println!("[{n:>4}]");
    println!("[{n:>6}]");
    println!("[{n:<1}]");
    println!("[{n:<2}]");
    println!("[{n:<3}]");
    println!("[{n:<4}]");
    println!("[{n:<6}]");
    println!("[{n:^10}]");
    println!("[{n:^9}]");
    println!("[{n:^8}]");
    println!("[{n:^7}]");
    println!("[{n:^6}]");
    println!("[{n:01}]");
    println!("[{n:02}]");
    println!("[{n:03}]");
    println!("[{n:04}]");
    println!("[{n:06}]");
    println!("[{n:#x}] [{n:#b}]");
    println!("[{a:#x}] [{a:#b}]");
    println!("{{literal braces}}");
}

/*Output:
[3.14]
[3.141593]
[47]
[47]
[ 47]
[  47]
[    47]
[47]
[47]
[47 ]
[47  ]
[47    ]
[    47    ]
[   47    ]
[   47   ]
[  47   ]
[  47  ]
[47]
[47]
[047]
[0047]
[000047]
[0x2f] [0b101111]
[0x2a] [0b101010]
{literal braces}
*/