//! What a course in electronics calculates, beside the sums of a breadboard: the beat of a 555, the gain of an op amp, what a coil and
//! a capacitor swing at, decibels, the turns of a transformer, the wire for a current, how fast a robot rolls.
//!
//! Round 28, 30 December 2026. "555 timer frequency 1k 10k 10uF" got "I have no note on that yet", though all of it is given. Each of
//! these is one line out of the first book on electronics, worked out with every step, as `formulas.rs` does it.

use super::*;

pub(super) const WORKS: &[fn(&[Given], &[String]) -> Option<Answer>] =
    &[timer_555, gain, resonance, reactance, decibels, turns, effective, bits_for, sampling, energy, wire, carries, wheel, gears, teeth, torque];

/// The word that stands first of these, by its place.
fn first_of(words: &[String], any_of: &str) -> usize {
    words.iter().position(|word| is_in(word, any_of)).unwrap_or(usize::MAX)
}

/// "555 timer frequency with r1 1k r2 10k c 10uf": the usual circuit that never stands still.
fn timer_555(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "ne555 lm555 timer astable frequency freq r1 r2 ra rb c c1 duty cycle circuit high low time multivibrator pulse blink rate oscillator";
    // The name of the chip is read as a number.
    let is_the_chip = |number: &&Given| number.of == Nothing && number.value == 555.0;
    let parts: Vec<Given> = given.iter().filter(|number| !is_the_chip(number)).copied().collect();
    let is_named = parts.len() < given.len() || says(words, "ne555 lm555 astable");
    let (ohms, farads) = (all(&parts, Ohms), one(&parts, Farads)?);
    let [first, second] = ohms.as_slice() else { return None };
    if !is_named || parts.len() != 3 || !only(words, own) || *first <= 0.0 || *second <= 0.0 || farads <= 0.0 {
        return None;
    }
    let (high, low) = (0.693 * (first + second) * farads, 0.693 * second * farads);
    Some(worked(
        "The beat of a 555",
        vec![
            Row::result("Frequency", format!("1.44 / (({} + 2 x {}) x {}) = {}", shown(*first, Ohms), shown(*second, Ohms), shown(farads, Farads), shown(1.44 / ((first + 2.0 * second) * farads), Hertz))),
            Row::plain("High for", format!("0.693 x ({} + {}) x {} = {}", shown(*first, Ohms), shown(*second, Ohms), shown(farads, Farads), shown(high, Seconds))),
            Row::plain("Low for", format!("0.693 x {} x {} = {}", shown(*second, Ohms), shown(farads, Farads), shown(low, Seconds))),
            Row::plain("On for", format!("{} percent of each round", sums::number(near(100.0 * high / (high + low))))),
            Row::plain("Where", "The first resistor goes from plus to pin 7, the second from 7 to 6 and 2, and the capacitor from there to ground."),
        ],
        &["duty-cycle"],
    ))
}

/// "Gain of a non inverting amplifier with 10k and 1k".
fn gain(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "gain op amp opamp operational amplifier amplification inverting non noninverting rf rin r1 r2 ri rg feedback input resistor resistors voltage circuit";
    let numbers = as_ohms(given);
    let ohms = all(&numbers, Ohms);
    let [one_of_them, other] = ohms.as_slice() else { return None };
    if given.len() != 2 || !only(words, own) || !says(words, "gain amplification") || !says(words, "op opamp operational inverting noninverting rf feedback") || ohms.iter().any(|ohms| *ohms <= 0.0) {
        return None;
    }
    // Who says which is which is believed. Otherwise the larger one leads back.
    let is_first = match (first_of(words, "rf feedback"), first_of(words, "rin ri rg r1 input")) {
        (usize::MAX, _) | (_, usize::MAX) => one_of_them >= other,
        (back, front) => back < front,
    };
    let (back, front) = if is_first { (*one_of_them, *other) } else { (*other, *one_of_them) };
    let ratio = back / front;
    let straight = Row::result("Not turned over", format!("1 + {} / {} = {}", shown(back, Ohms), shown(front, Ohms), sums::number(near(1.0 + ratio))));
    let turned = Row::result("Turned over", format!("-{} / {} = -{}", shown(back, Ohms), shown(front, Ohms), sums::number(near(ratio))));
    let mut rows = match (says(words, "inverting"), says(words, "non noninverting")) {
        (_, true) => vec![straight],
        (true, false) => vec![turned],
        _ => vec![straight, turned],
    };
    rows.push(Row::plain("Back from the output", shown(back, Ohms)));
    rows.push(Row::plain("To ground, or from the signal", shown(front, Ohms)));
    rows.push(Row::plain("Mind", "The output never leaves the supply: with 3.3 V below it, 0.5 V times ten stays at 3.3."));
    Some(worked("The gain of an op amp", rows, &[]))
}

/// "Resonant frequency of 10uH and 100pF".
fn resonance(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "resonant resonance frequency freq lc l c circuit tank coil inductor inductance capacitor capacitance oscillator tuned";
    let (coil, farads) = (one(given, Henries)?, one(given, Farads)?);
    if given.len() != 2 || !only(words, own) || coil <= 0.0 || farads <= 0.0 {
        return None;
    }
    let hertz = 1.0 / (2.0 * std::f64::consts::PI * (coil * farads).sqrt());
    Some(worked(
        "What a coil and a capacitor swing at",
        vec![
            Row::result("Frequency", shown(hertz, Hertz)),
            Row::plain("The way to it", format!("1 / (2 x 3.14 x the root of {} x {})", shown(coil, Henries), shown(farads, Farads))),
            Row::plain("Twice as fast", "takes a quarter of either of them."),
        ],
        &[],
    ))
}

/// "Reactance of 100nF at 1 kHz".
fn reactance(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "reactance impedance xc xl capacitor capacitive inductor inductive coil ac resistance ohms at frequency";
    let hertz = one(given, Hertz).filter(|hertz| *hertz > 0.0)?;
    if given.len() != 2 || !only(words, own) || !says(words, "reactance impedance xc xl resistance") {
        return None;
    }
    let row = if let Some(farads) = one(given, Farads).filter(|farads| *farads > 0.0) {
        Row::result("It holds back like", format!("1 / (2 x 3.14 x {} x {}) = {}", shown(hertz, Hertz), shown(farads, Farads), shown(1.0 / (2.0 * std::f64::consts::PI * hertz * farads), Ohms)))
    } else {
        let coil = one(given, Henries).filter(|coil| *coil > 0.0)?;
        Row::result("It holds back like", format!("2 x 3.14 x {} x {} = {}", shown(hertz, Hertz), shown(coil, Henries), shown(2.0 * std::f64::consts::PI * hertz * coil, Ohms)))
    };
    Some(worked("What a part does to AC", vec![row, Row::plain("Mind", "A capacitor lets more through the faster it swings, and a coil less.")], &["decoupling"]))
}

/// "20 dB as ratio", "gain of 10 in dB", "20 dBm in mW".
fn decibels(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "db dbm decibel decibels ratio gain times factor power voltage signal strength amplitude mw milliwatt milliwatts watt watts loss attenuation convert converted conversion into equal equals";
    if given.len() != 1 || !only(words, own) {
        return None;
    }
    if let Some(level) = one(given, DecibelMilliwatts) {
        return Some(worked(
            format!("{} dBm", sums::number(level)),
            vec![
                Row::result("Power", format!("10 to the power of {} / 10 = {}", sums::number(level), shown(10f64.powf(level / 10.0) * 1e-3, Watts))),
                Row::plain("What it counts from", "0 dBm are 1 mW, and each 10 more are ten times as much. Wi-Fi of -50 is strong, and -80 is weak."),
            ],
            &[],
        ));
    }
    if let Some(level) = one(given, Decibels) {
        return Some(worked(
            format!("{} dB", sums::number(level)),
            vec![
                Row::result("Voltage", format!("10 to the power of {} / 20 = {} times", sums::number(level), sums::number(near(10f64.powf(level / 20.0))))),
                Row::result("Power", format!("10 to the power of {} / 10 = {} times", sums::number(level), sums::number(near(10f64.powf(level / 10.0))))),
            ],
            &[],
        ));
    }
    let times = one(given, Nothing).filter(|times| *times > 0.0 && says(words, "db decibel decibels"))?;
    Some(worked(
        format!("{} times in decibels", sums::number(times)),
        vec![
            Row::result("Voltage", format!("20 x log({}) = {} dB", sums::number(times), sums::number(near(20.0 * times.log10())))),
            Row::result("Power", format!("10 x log({}) = {} dB", sums::number(times), sums::number(near(10.0 * times.log10())))),
        ],
        &[],
    ))
}

/// "Transformer 220V to 12V turns ratio".
fn turns(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "transformer turns ratio winding windings primary secondary coil step down up mains ac";
    let volts = all(given, Volts);
    let [first, second] = volts.as_slice() else { return None };
    if given.len() != 2 || !only(words, own) || !says(words, "transformer winding windings") || *first <= 0.0 || *second <= 0.0 {
        return None;
    }
    let (high, low) = (first.max(*second), first.min(*second));
    Some(worked(
        "The turns of a transformer",
        vec![
            Row::result("Turns", format!("{} / {} = {} to 1", shown(high, Volts), shown(low, Volts), sums::number(near(high / low)))),
            Row::plain("Current", format!("goes the other way: 1 A at {} is {} at {}.", shown(low, Volts), shown(low / high, Amps), shown(high, Volts))),
            Row::plain("Mind", "It works with AC only. What hangs on the mains is for a finished adapter, and not for a breadboard."),
        ],
        &["transformer"],
    ))
}

/// "RMS of 12V peak", "peak voltage of 220V AC".
fn effective(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "rms effective peak amplitude voltage current ac sine wave value mains maximum";
    let number = given.first().filter(|number| given.len() == 1 && matches!(number.of, Volts | Amps) && number.value > 0.0)?;
    let (to_rms, to_peak) = (first_of(words, "rms effective"), first_of(words, "peak amplitude maximum"));
    // "Peak to peak" is twice of it, and another question.
    if (to_rms == usize::MAX && to_peak == usize::MAX) || !only(words, own) || words.iter().filter(|word| *word == "peak").count() > 1 {
        return None;
    }
    const ROOT: f64 = std::f64::consts::SQRT_2;
    let row = if to_rms < to_peak {
        Row::result("Effective, RMS", format!("{} / 1.414 = {}", shown(number.value, number.of), shown(number.value / ROOT, number.of)))
    } else {
        Row::result("At its peak", format!("{} x 1.414 = {}", shown(number.value, number.of), shown(number.value * ROOT, number.of)))
    };
    Some(worked("Peak and effective value", vec![row, Row::plain("What it means", "The effective value warms a resistor as much as DC of that size. It holds for a sine, as from the mains.")], &["rectifier"]))
}

/// "How many bits for 1000 values".
fn bits_for(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "bits bit values value numbers number steps step levels level states state count counting represent store different up binary digits";
    let many = one(given, Nothing).filter(|many| given.len() == 1 && many.fract() == 0.0 && (2.0..=1e15).contains(many))?;
    if !only(words, own) || !says(words, "bits bit") || !says(words, "many") || !says(words, "values value numbers steps levels states count represent store") {
        return None;
    }
    let bits = many.log2().ceil();
    Some(worked(
        format!("Bits for {} values", sums::number(many)),
        vec![
            Row::result("Bits", sums::number(bits)),
            Row::plain("Enough", format!("2 to the power of {} = {}", sums::number(bits), sums::number(2f64.powf(bits)))),
            Row::plain("One less", format!("2 to the power of {} = {}", sums::number(bits - 1.0), sums::number(2f64.powf(bits - 1.0)))),
            Row::plain("In Rust", match bits as u32 { 0..=8 => "u8", 9..=16 => "u16", 17..=32 => "u32", _ => "u64" }),
        ],
        &["integers"],
    ))
}

/// "Nyquist frequency for 10 kHz".
fn sampling(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "nyquist sampling sample samples rate frequency freq signal minimum least theorem audio sound measure";
    let hertz = one(given, Hertz).filter(|hertz| given.len() == 1 && *hertz > 0.0)?;
    if !only(words, own) || !says(words, "nyquist sampling sample") {
        return None;
    }
    Some(worked(
        format!("Measuring {}", shown(hertz, Hertz)),
        vec![
            Row::result("More than", format!("2 x {} = {}", shown(hertz, Hertz), shown(2.0 * hertz, Hertz))),
            Row::plain("To see its shape", format!("ten times as often: {}", shown(10.0 * hertz, Hertz))),
            Row::plain("Too seldom", "shows a slow wave that is not there. A filter before the ADC keeps the quick ones out."),
        ],
        &["noise"],
    ))
}

/// "Energy in a 1000uF capacitor at 12V".
fn energy(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "energy joule joules stored store charge charged capacitor capacitors coulomb coulombs hold holds";
    let (farads, volts) = (one(given, Farads)?, one(given, Volts)?);
    if given.len() != 2 || !only(words, own) || !says(words, "energy joule joules stored store charge hold holds") {
        return None;
    }
    let joules = 0.5 * farads * volts * volts;
    let in_joules = |value: f64| if value >= 1.0 { format!("{} J", sums::number(near(value))) } else { format!("{} mJ", sums::number(near(value * 1000.0))) };
    let charge = farads * volts;
    Some(worked(
        "What a capacitor holds",
        vec![
            Row::result("Energy", format!("{} x {} x {} / 2 = {}", shown(farads, Farads), shown(volts, Volts), shown(volts, Volts), in_joules(joules))),
            Row::plain("Charge", format!("{} x {} = {}", shown(farads, Farads), shown(volts, Volts), if charge >= 1.0 { format!("{} C", sums::number(near(charge))) } else { format!("{} mC", sums::number(near(charge * 1000.0))) })),
        ],
        &["cap-polar"],
    ))
}

/// Copper wire: its number, its thickness in square millimeters, what a meter of it resists, and what a short free one carries.
const WIRES: [(f64, f64, f64, f64); 11] = [
    (30.0, 0.05, 0.339, 0.5),
    (28.0, 0.08, 0.213, 0.8),
    (26.0, 0.13, 0.134, 1.3),
    (24.0, 0.2, 0.0842, 2.0),
    (22.0, 0.33, 0.053, 3.0),
    (20.0, 0.52, 0.0333, 5.0),
    (18.0, 0.82, 0.021, 8.0),
    (16.0, 1.3, 0.0132, 13.0),
    (14.0, 2.1, 0.0083, 18.0),
    (12.0, 3.3, 0.0052, 25.0),
    (10.0, 5.3, 0.0033, 35.0),
];

/// "How thick a wire for 5 amps", "voltage drop over 5 m of AWG 22 wire at 1A".
fn wire(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "wire wires cable cables gauge awg thick thickness thin size voltage drop drops over long length copper way loss loses carry stand handle current type kind";
    let amps = one(given, Amps).filter(|amps| (0.01..=35.0).contains(amps))?;
    let meters = one(given, Meters).filter(|meters| (0.05..=500.0).contains(meters));
    if !only(words, own) || !says(words, "wire wires cable cables awg gauge") {
        return None;
    }
    let of_wire = |awg: f64| WIRES.iter().find(|(number, ..)| *number == awg);
    let lost = |per_meter: f64, meters: f64| 2.0 * meters * per_meter * amps;
    if let Some(awg) = one(given, Nothing).filter(|_| says(words, "awg gauge")) {
        let (_, square, per_meter, carries) = of_wire(awg)?;
        let meters = meters.filter(|_| given.len() == 3)?;
        return Some(worked(
            format!("{} of AWG {}", shown(meters, Meters), sums::number(awg)),
            vec![
                Row::result("Lost on the way", format!("2 x {} x {} mohm x {} = {}", shown(meters, Meters), sums::number(near(per_meter * 1000.0)), shown(amps, Amps), shown(lost(*per_meter, meters), Volts))),
                Row::plain("Twice", "for the current goes there and comes back."),
                Row::plain("This wire", format!("{} square millimeters, good for about {}.", sums::number(*square), shown(*carries, Amps))),
            ],
            &["voltage-drop"],
        ));
    }
    if given.len() != 1 + usize::from(meters.is_some()) || !says(words, "thick thickness gauge awg size what which kind type") {
        return None;
    }
    // Over a long way no more than a quarter of a volt shall be lost.
    let fits = |(_, _, per_meter, carries): &&(f64, f64, f64, f64)| *carries >= amps && meters.is_none_or(|meters| lost(*per_meter, meters) <= 0.25);
    let (awg, square, per_meter, carries) = WIRES.iter().find(fits)?;
    let way = meters.unwrap_or(1.0);
    Some(worked(
        format!("A wire for {}", shown(amps, Amps)),
        vec![
            Row::result("Take", format!("AWG {}, {} square millimeters, or a thicker one", sums::number(*awg), sums::number(*square))),
            Row::plain("Good for", format!("about {} as a short free wire", shown(*carries, Amps))),
            Row::plain(format!("Lost over {}", shown(way, Meters)), format!("2 x {} x {} mohm x {} = {}", shown(way, Meters), sums::number(near(per_meter * 1000.0)), shown(amps, Amps), shown(lost(*per_meter, way), Volts))),
            Row::plain("Mind", "A smaller number is a thicker wire. Jumper wires have 26 or 28, and a breadboard stands 1 A."),
        ],
        &["voltage-drop"],
    ))
}

/// "How many amps can 22 AWG wire carry", "max current for 18 gauge wire".
fn carries(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "wire wires cable cables copper gauge awg current amps amp ampere amperes amperage ampacity max maximum carry carries handle handles stand rating rated capacity safe safely take through";
    let awg = one(given, Nothing)?;
    if given.len() != 1 || !only(words, own) || !says(words, "awg gauge") || !says(words, "current amps amp ampere amperes amperage ampacity carry carries handle handles stand rating capacity") {
        return None;
    }
    let (_, square, per_meter, amps) = WIRES.iter().find(|(number, ..)| *number == awg)?;
    Some(worked(
        format!("A wire of AWG {}", sums::number(awg)),
        vec![
            Row::result("Carries", format!("about {} as a short free wire", shown(*amps, Amps))),
            Row::plain("In a bundle", format!("{}: there the warmth cannot get away.", shown(*amps / 2.0, Amps))),
            Row::plain("It is thick", format!("{} square millimeters", sums::number(*square))),
            Row::plain("Lost over 1 m", format!("2 x {} mohm x {} = {}, there and back", sums::number(near(per_meter * 1000.0)), shown(*amps, Amps), shown(2.0 * per_meter * amps, Volts))),
        ],
        &["voltage-drop"],
    ))
}

/// "How fast does a robot go with 65 mm wheels at 200 rpm".
fn wheel(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "wheel wheels tire tires robot car speed fast quick go goes drive drives diameter motor turning running travel travels";
    let (round, wide) = (one(given, Hertz)?, one(given, Meters)?);
    if given.len() != 2 || !only(words, own) || !says(words, "wheel wheels tire robot car") || !(0.005..=1.0).contains(&wide) || round <= 0.0 {
        return None;
    }
    let speed = std::f64::consts::PI * wide * round;
    Some(worked(
        "How fast it rolls",
        vec![
            Row::result("Speed", format!("3.14 x {} x {} = {} in a second", shown(wide, Meters), sums::number(near(round)), shown(speed, Meters))),
            Row::plain("In an hour", format!("{} km", sums::number(near(speed * 3.6)))),
            Row::plain("Turns in a second", format!("{} / 60 = {}", sums::number(near(round * 60.0)), sums::number(near(round)))),
            Row::plain("Under load", "a motor turns slower: count on two thirds of it."),
        ],
        &["motor-speed"],
    ))
}

/// "Gear ratio 48:1 with a motor of 10000 rpm".
fn gears(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "gear gears gearbox ratio motor output speed rpm shaft reduction turns";
    let round = one(given, Hertz).filter(|round| *round > 0.0)?;
    let numbers = all(given, Nothing);
    let ratio = match numbers.as_slice() {
        [ratio] => *ratio,
        [one, other] if one.min(*other) == 1.0 => one.max(*other),
        _ => return None,
    };
    if given.len() != 1 + numbers.len() || !only(words, own) || !says(words, "gear gears gearbox ratio reduction") || ratio <= 0.0 {
        return None;
    }
    Some(worked(
        format!("Behind a gear of {} to 1", sums::number(ratio)),
        vec![
            Row::result("Speed", format!("{} / {} = {} turns in a minute", sums::number(near(round * 60.0)), sums::number(ratio), sums::number(near(round * 60.0 / ratio)))),
            Row::plain("Force", format!("up to {} times as much, less what the gear itself takes.", sums::number(ratio))),
        ],
        &["motor-speed"],
    ))
}

/// "Gear ratio of 10 to 40 teeth". The gear at the motor is the one that is named first.
fn teeth(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "gear gears wheel wheels ratio teeth tooth driving driven drive drives motor small large big pinion turns speed output input";
    let numbers = all(given, Nothing);
    let [first, second] = numbers.as_slice() else { return None };
    if given.len() != 2 || !only(words, own) || !says(words, "teeth tooth") || *first < 1.0 || *second < 1.0 {
        return None;
    }
    let ratio = second / first;
    let effect = if ratio >= 1.0 {
        format!("turns {} times slower, and up to {} times as strong.", sums::number(near(ratio)), sums::number(near(ratio)))
    } else {
        format!("turns {} times faster, and has that much less force.", sums::number(near(1.0 / ratio)))
    };
    Some(worked(
        format!("Gears of {} and {} teeth", sums::number(*first), sums::number(*second)),
        vec![
            Row::result("Ratio", format!("{} / {} = {} to 1", sums::number(*second), sums::number(*first), sums::number(near(ratio)))),
            Row::plain("The second gear", effect),
            Row::plain("The other way round", format!("with the motor at the second gear it is {} to 1.", sums::number(near(1.0 / ratio)))),
        ],
        &["motor-speed"],
    ))
}

/// "What servo to lift 1 kg with an arm of 10 cm".
fn torque(given: &[Given], words: &[String]) -> Option<Answer> {
    let own = "torque servo servos motor motors stepper lift lifts lifting arm arms robot robotic weight hold holds distance strong load long length joint shaft at end which required";
    let (kilos, meters) = (one(given, Kilograms).filter(|kilos| *kilos > 0.0)?, one(given, Meters).filter(|meters| *meters > 0.0)?);
    if given.len() != 2 || !only(words, own) || !says(words, "torque lift lifts lifting hold holds servo motor strong") {
        return None;
    }
    let need = kilos * meters * 100.0;
    let fitting = match need * 2.0 {
        ..=1.8 => "An SG90 holds that: about 1.8 kg cm.",
        ..=10.0 => "An MG996R holds that: about 10 kg cm.",
        ..=20.0 => "A large servo of 20 kg cm holds that, such as a DS3218.",
        _ => "That is too much for a common servo. Shorten the arm, put a weight on its other side, or take a motor with a gear.",
    };
    Some(worked(
        "How strong it has to be",
        vec![
            Row::result("Torque", format!("{} kg x {} cm = {} kg cm", sums::number(near(kilos)), sums::number(near(meters * 100.0)), sums::number(near(need)))),
            Row::result("Take twice that", format!("{} kg cm, for the arm weighs something too and has to get moving.", sums::number(near(need * 2.0)))),
            Row::plain("For example", fitting),
        ],
        &["servo"],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tutor::facts::Sign;

    fn told(question: &str) -> String {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let Some(answer) = reply(question, board) else { return String::new() };
        answer.rows.iter().filter(|row| row.sign == Sign::Result).map(|row| row.value.as_str()).collect::<Vec<_>>().join(" | ")
    }

    #[test]
    fn what_a_course_in_electronics_calculates() {
        for (question, wanted) in [
            ("555 timer frequency 1k 10k 10uf", "1.44 / ((1k + 2 x 10k) x 10 uF) = 6.86 Hz"),
            ("555 astable frequency with r1 1k r2 10k c 1uf", "68.6 Hz"),
            ("gain of a non inverting amplifier with 10k and 1k", "1 + 10k / 1k = 11"),
            ("inverting op amp gain rin 10k rf 47k", "-47k / 10k = -4.7"),
            ("op amp gain rf 100k rin 10k", "1 + 100k / 10k = 11 | -100k / 10k = -10"),
            ("resonant frequency of 10uh and 100pf", "5.03 MHz"),
            ("reactance of 100nf at 1khz", "1.59k"),
            ("reactance of 10mh coil at 1khz", "62.8 ohms"),
            ("20 db as ratio", "= 10 times"),
            ("gain of 100 in db", "20 x log(100) = 40 dB"),
            ("20 dbm in mw", "= 100 mW"),
            ("convert 20 dbm to watts", "= 100 mW"),
            ("how many amps can 22 awg wire carry", "about 3 A as a short free wire"),
            ("max current for 18 gauge wire", "about 8 A"),
            ("gear ratio 10 to 40 teeth", "40 / 10 = 4 to 1"),
            ("gear with 40 teeth driving a gear with 20 teeth", "20 / 40 = 0.5 to 1"),
            ("transformer 220v to 12v turns ratio", "220 V / 12 V = 18.3 to 1"),
            ("rms of 12v peak", "12 V / 1.414 = 8.49 V"),
            ("peak voltage of 220v ac", "220 V x 1.414 = 311 V"),
            ("how many bits for 1000 values", "10"),
            ("nyquist rate for 10khz", "2 x 10 kHz = 20 kHz"),
            ("energy in a 1000uf capacitor at 12v", "= 72 mJ"),
            ("how thick a wire for 5 amps", "AWG 20, 0.52 square millimeters"),
            ("voltage drop over 5 m of awg 22 wire at 1 amp", "= 530 mV"),
            ("how fast does a robot go with 65 mm wheels at 200 rpm", "= 68.1 cm in a second"),
            ("gear ratio 48:1 motor 10000 rpm", "10000 / 48 = 208 turns in a minute"),
            ("what servo to lift 0.5 kg with an arm of 10 cm", "0.5 kg x 10 cm = 5 kg cm"),
        ] {
            let said = told(question);
            assert!(said.contains(wanted), "{question}: {said}");
        }
        for question in ["how does a 555 work", "what is gain", "my transformer hums at 220v", "how many bits does a u8 have", "wheel of 65 mm", "20 db quieter than my fan of 3 watts"] {
            assert_eq!(told(question), "", "{question}");
        }
    }
}
