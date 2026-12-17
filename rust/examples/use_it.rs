// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
// Twenty seconds of a quiet tone: the gain lifts it to TARGET.
use wbs_leveler::M406L;
use serde_json::json;

fn main() {
    let mut m = M406L::new();
    m.set(json!({"target_lufs": -23.0, "rise_s": 3.0}).as_object().unwrap()).expect("a setting in its range");
    let mut left: Vec<f32> = (0..960000).map(|i| 0.02 * (i as f32 * 0.1309).sin()).collect();
    let mut right = left.clone();
    for (l, r) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
        m.process(48000, &mut [l, r]); // planar blocks, changed in place
    }
    println!("{}", m.meters());
}
