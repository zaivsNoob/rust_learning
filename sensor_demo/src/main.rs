struct Sensor {
    id: u32,
    temp: f64,
    label: String,
}

impl Drop for Sensor {
    fn drop(&mut self) {
        println!("Sensor {} cleaned up", self.id);
    }
}

// ---------- Ownership & borrowing ----------

// Shared borrow: can read, cannot change.
fn read(s: &Sensor) {
    println!("Reading sensor {} ({}): {} C", s.id, s.label, s.temp);
}

// Mutable borrow: can read AND change.
fn calibrate(s: &mut Sensor, offset: f64) {
    s.temp += offset;
}

// Move: takes ownership, the sensor is dropped when this function ends.
fn shutdown(s: Sensor) {
    println!("Shutting down sensor {}", s.id);
}

// ---------- Lifetimes ----------

// Two input references -> we must say which one the result borrows from.
// 'a = "the result is valid only while BOTH a and b are alive".
fn hotter<'a>(a: &'a Sensor, b: &'a Sensor) -> &'a Sensor {
    if a.temp > b.temp { a } else { b }
}

// One input reference -> lifetime elision: the compiler fills in 'a for us.
// Same as: fn label_of<'a>(s: &'a Sensor) -> &'a str
fn label_of(s: &Sensor) -> &str {
    &s.label
}

// The result only ever borrows from `a`, so `b` gets no lifetime link.
fn first_id<'a>(a: &'a Sensor, _b: &Sensor) -> &'a u32 {
    &a.id
}

// A struct that BORROWS a sensor: a Monitor cannot outlive its Sensor.
struct Monitor<'a> {
    sensor: &'a Sensor,
}

impl<'a> Monitor<'a> {
    fn report(&self) {
        println!("Monitor: sensor {} is at {} C", self.sensor.id, self.sensor.temp);
    }
}

fn main() {
    // --- 1. Ownership, borrowing, mutable borrowing, move ---
    let mut s = Sensor { id: 7, temp: 20.0, label: String::from("boiler") };
    read(&s);
    calibrate(&mut s, 1.5);
    read(&s);

    // TRY: shared borrow + mutable borrow at the same time -> error[E0502]
    // let r = &s;
    // calibrate(&mut s, 1.0);
    // println!("{}", r.id);

    // --- 2. Lifetimes in functions ---
    let s1 = Sensor { id: 1, temp: 30.0, label: String::from("pump") };
    let s2 = Sensor { id: 2, temp: 45.0, label: String::from("motor") };

    let h = hotter(&s1, &s2);
    println!("Hotter: sensor {}", h.id);
    println!("Label of s1: {}", label_of(&s1));

    // TRY: s3 dies before `h2` is used -> error[E0597]: `s3` does not live long enough
    // let h2;
    // {
    //     let s3 = Sensor { id: 3, temp: 50.0, label: String::from("fan") };
    //     h2 = hotter(&s1, &s3);
    // }
    // println!("Hotter: sensor {}", h2.id);

    // This one COMPILES: first_id's result borrows only from `a` (s1), not from s4.
    let id;
    {
        let s4 = Sensor { id: 4, temp: 10.0, label: String::from("valve") };
        id = first_id(&s1, &s4);
    } // s4 dropped here - fine, `id` doesn't borrow from it
    println!("First id: {}", id);

    // --- 3. Lifetimes in structs ---
    let m = Monitor { sensor: &s };
    m.report();

    // TRY: Monitor outlives the sensor it watches -> error[E0597]
    // let m2;
    // {
    //     let s5 = Sensor { id: 5, temp: 0.0, label: String::from("tank") };
    //     m2 = Monitor { sensor: &s5 };
    // }
    // m2.report();

    // --- 4. Move: ownership goes into shutdown, sensor 7 is dropped there ---
    shutdown(s);

    // TRY: use after move -> error[E0382]
    // read(&s);

    println!("end of main");
} // s2, then s1 are dropped here (reverse order of declaration)
