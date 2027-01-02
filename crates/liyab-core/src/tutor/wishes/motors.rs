//! What a small DC motor shall do behind its driver: "one button for each direction", "turn round at the limit switches", "both directions
//! for 5 seconds each", "faster and slower little by little", "the speed from the serial monitor".
//!
//! Round 30, 1 January 2027, out of the same 240 titles as `steppers.rs`. On and off, for a while, and by a knob stand in `wishes.rs`
//! and `follows.rs`.

use super::*;

const MOTOR: &str = "motor motors l298n l293d l298 drv8833 tb6612 tb6612fng l9110 l9110s mx1508";
const AROUND: &str = "dc small gear geared toy bo wheel wheels driver shield module bridge h motor motors move moves moving movement turn turns turning rotate rotates rotating rotation spin spins spinning run runs running drive drives driving \
    go goes going control controls controlling using use with and then the a an to of in by at on for each one two other another second first way ways direction directions properly time code write program again same";
const WAYS: &str = "back forth fro forward forwards backward backwards clockwise counterclockwise anticlockwise counter anti cw ccw reverse reverses reversing reversed left right both change changes changing switch switches";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Goal {
    TwoButtons,
    RoundAtAPress,
    BetweenSwitches,
    /// So long the one way, and so long the other.
    BothWays { each: u32, is_said: bool },
    FasterAndSlower,
    /// Two buttons for the speed.
    FasterByAPress,
    Typed,
}

pub(super) fn goal_in(question: &str) -> Option<Goal> {
    if question.len() > 170 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let mut words = words_in(question);
    // "One way for 2 seconds and the other way for 2 seconds": the same time said twice is one.
    let for_so_long = |at: usize| words.get(at..at + 3).filter(|three| three[0] == "for" && number(&three[1]).is_some() && unit_of_time(&three[2], true).is_some()).map(<[String]>::to_vec);
    let lasting: Vec<(usize, Vec<String>)> = (0..words.len()).filter_map(|at| Some((at, for_so_long(at)?))).collect();
    if let [(_, one), (at, other)] = lasting.as_slice() {
        if one == other {
            let at = *at;
            words.drain(at..at + 3);
        }
    }
    // A servo and a stepper have their own files, and a brushless motor and one that shakes are other things.
    if !has(MOTOR, &words) || has("servo servos stepper steppers brushless bldc esc vibration sensor pump fan relay relays", &words) || words.len() > 30 || heard::is_no_order(&words) {
        return None;
    }
    let times = take_times(&mut words)?;
    let said = format!(" {} ", words.join(" "));
    let says = |ways: &[&str]| ways.iter().any(|way| said.contains(way));
    let found = |goal: Goal, more: &[&str]| {
        let is_known = |word: &String| is_in(word, MOTOR) || [ASK, AROUND, WAYS].iter().chain(more).any(|list| is_in(word, list));
        let strange: Vec<&String> = words.iter().filter(|word| !is_known(word)).collect();
        (strange.len() <= 2 && !strange.iter().any(|word| heard::is_a_part(word))).then_some(goal)
    };
    const BUTTONS: &str = "button buttons press presses pressed pressing push pushed pushbutton pushbuttons hold holds held while when 2";
    let goes_both_ways = has("reverse reverses reversing direction directions", &words)
        || (has("left", &words) && has("right", &words))
        || (says(&[" the other way "]) && (says(&[" one way "]) || times.every.is_some()))
        || says(&[" both ways ", " back and forth ", " forward and back ", " forward and backward ", " forwards and backwards ", " clockwise and counterclockwise ", " clockwise and anticlockwise ", " cw and ccw ", " left and right "]);
    let names_a_switch = has("endstop endstops", &words) || says(&[" limit switch ", " limit switches ", " end stops ", " end switches "]);
    if names_a_switch {
        let has_both = has("switches endstops", &words) || says(&[" 2 limit "]);
        return (has_both && times == Times::default() && !has("button buttons", &words)).then(|| found(Goal::BetweenSwitches, &["limit endstop endstops end stops 2 between until reaches reached hits hit stop stops"])).flatten();
    }
    let is_speed = has("speed faster slower", &words) || says(&[" speed up "]);
    if has("button buttons pushbutton pushbuttons", &words) {
        let has_two = has("buttons pushbuttons", &words) || says(&[" one button ", " another button ", " other button "]);
        if is_speed {
            return (has_two && times == Times::default()).then(|| found(Goal::FasterByAPress, &[BUTTONS, "speed faster slower increase decrease up down"])).flatten();
        }
        // "DC motor with 2 buttons": one for each way is what two are for, where nothing else is said.
        let is_bare = has_two && !has("on off start starts stop stops toggle led light and either any each several", &words);
        if !(goes_both_ways || is_bare) || times != Times::default() {
            return None;
        }
        return found(if has_two { Goal::TwoButtons } else { Goal::RoundAtAPress }, &[BUTTONS]);
    }
    if has("serial", &words) && !has("print prints show display displays", &words) {
        return is_speed.then(|| found(Goal::Typed, &["serial monitor speed set input type typed enter send number value from via through user faster slower"])).flatten();
    }
    if has("when while sensor knob potentiometer pot joystick remote encoder ldr pir distance temperature", &words) {
        return None;
    }
    if has("accelerate accelerates acceleration accelerating decelerate deceleration ramp ramping gradually smooth smoothly soft", &words) || says(&[" soft start ", " little by little ", " faster and slower ", " speed up and slow down "]) {
        return found(Goal::FasterAndSlower, &["accelerate accelerates acceleration accelerating decelerate deceleration ramp ramping gradually soft start little speed up down slow increase decrease faster slower smooth smoothly pwm millis"]);
    }
    let each = times.lasts.or(times.after).or(times.every);
    // "Pause between switching the direction": it comes to rest before it turns round, and that is the program.
    let rests_between = has("pause delay wait rest", &words) && has("between before when", &words);
    // "How do I reverse a DC motor" asks how it is done, and a note explains that.
    let is_one_way = has("reverse reverses reversing direction directions", &words) && !says(&[" both ", " back and forth ", " forward and ", " forwards and ", " clockwise and ", " cw and ", " left and right ", " one way "]);
    (goes_both_ways && (!is_one_way || each.is_some() || rests_between) && times.count.is_none()).then_some(())?;
    found(Goal::BothWays { each: each.unwrap_or(2000), is_said: each.is_some() }, &["continuously repeat repeatedly loop forever stop automatically auto pause delay wait rest between before"])
}

pub(super) fn goal_made(goal: Goal, draft: &mut Draft) -> Made {
    let looped = |body: &str| format!("loop {{\n{}}}", moved_in(body, 1));
    draft.take("let mut motor = Motor::new({1}, {2});", "L298N", "driver", false);
    let two_buttons = |one: &str, other: &str, draft: &mut Draft| {
        draft.take(&format!("let mut {one} = Button::at({{1}});"), "button", "first button", false);
        draft.take(&format!("let mut {other} = Button::at({{1}});"), "button", "second button", false);
    };
    let (title, voice, code) = match goal {
        Goal::TwoButtons => {
            two_buttons("ahead", "back", draft);
            const BODY: &str = "if ahead.is_pressed() {\n    motor.speed(70);\n} else if back.is_pressed() {\n    motor.speed(-70);  // the other way round\n} else {\n    motor.stop();\n}\nwait_ms(10);";
            ("One button turns the motor ahead, and the other one back".to_string(), "wish-state", looped(BODY))
        }
        Goal::RoundAtAPress => {
            draft.say("The button is the one on the board.");
            const BODY: &str = "if board.button.was_pressed() {\n    motor.stop();\n    wait_ms(300);  // it comes to rest before it turns round\n    way = -way;\n}\nmotor.speed(way * 70);\nwait_ms(10);";
            ("Each press turns the motor the other way round".to_string(), "wish-moment", format!("let mut way = 1;\n{}", looped(BODY)))
        }
        Goal::BetweenSwitches => {
            draft.take("let first = board.input_pullup({1});  // each switch joins its pin to ground when it is reached", "limit switch", "first switch", false);
            draft.take("let last = board.input_pullup({1});", "limit switch", "last switch", false);
            draft.say("If it runs into the wrong switch and does not turn round, change the two switches.");
            const BODY: &str = "if last.is_low() {\n    way = -1;\n}\nif first.is_low() {\n    way = 1;\n}\nmotor.speed(way * 60);\nwait_ms(5);";
            ("The motor goes from one limit switch to the other and back".to_string(), "wish-state", format!("let mut way = 1;\n{}", looped(BODY)))
        }
        Goal::BothWays { each, is_said } => {
            if !is_said {
                draft.say("For how long each way you did not say: 2 seconds stand here.");
            }
            let pause = wait(each);
            let body = format!("motor.speed(70);\n{pause}\nmotor.stop();\nwait_ms(500);  // it comes to rest before it turns round\nmotor.speed(-70);  // the other way\n{pause}\nmotor.stop();\nwait_ms(500);");
            (format!("The motor turns one way for {}, and then the other way", as_said(each)), "wish-time", looped(&body))
        }
        Goal::FasterAndSlower => {
            const BODY: &str = "motor.ramp_to(100, 3000);  // faster and faster, in 3 seconds\nwait_ms(2000);\nmotor.ramp_to(0, 3000);  // and slower again\nwait_ms(1000);";
            ("The motor gets faster little by little, and slower again".to_string(), "wish-time", looped(BODY))
        }
        Goal::FasterByAPress => {
            two_buttons("faster", "slower", draft);
            draft.say("A small motor only begins to turn at 30 or so.");
            const BODY: &str = "if faster.was_pressed() && speed < 100 {\n    speed += 10;\n}\nif slower.was_pressed() && speed > 0 {\n    speed -= 10;\n}\nmotor.speed(speed);\nwait_ms(10);";
            ("One button makes the motor faster, and the other one slower".to_string(), "wish-moment", format!("let mut speed = 50;\n{}", looped(BODY)))
        }
        Goal::Typed => {
            draft.say("Type a number from -100 to 100 in the Serial tab and press Enter. Below zero it turns the other way.");
            const BODY: &str = "if let Some(speed) = heard().and_then(|line| line.number()) {\n    motor.speed(speed);\n    println!(\"speed {}\", speed);\n}\nwait_ms(20);";
            ("The motor turns as fast as the number you type".to_string(), "wish-moment", looped(BODY))
        }
    };
    let mut lines = draft.setup.clone();
    lines.push(code);
    Made { title, voice, code: lines.join("\n"), lesson: "a-dc-motor" }
}

/// One program for every kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    const GOALS: [Goal; 7] = [Goal::TwoButtons, Goal::RoundAtAPress, Goal::BetweenSwitches, Goal::BothWays { each: 5000, is_said: true }, Goal::FasterAndSlower, Goal::FasterByAPress, Goal::Typed];
    GOALS
        .into_iter()
        .filter_map(|goal| {
            let mut draft = Draft::on(on);
            let made = goal_made(goal, &mut draft);
            (!draft.is_crowded).then_some((format!("a motor: {}", made.title), made.code))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_people_want_of_a_motor_is_understood() {
        for (asked, wanted) in [
            ("How to properly reverse DC motor direction with 2 limit switches", Goal::BetweenSwitches),
            ("control dc motor direction with two buttons", Goal::TwoButtons),
            ("change the direction of the dc motor when I press the button", Goal::RoundAtAPress),
            ("DC Motor Acceleration", Goal::FasterAndSlower),
            ("DC Motor Acceleration with PWM", Goal::FasterAndSlower),
            ("smooth DC motor control with millis", Goal::FasterAndSlower),
            ("run the dc motor clockwise and counterclockwise for 5 seconds each", Goal::BothWays { each: 5000, is_said: true }),
            ("Reverse DC motor direction every second automatically", Goal::BothWays { each: 1000, is_said: true }),
            ("Pause between switching motor direction", Goal::BothWays { each: 2000, is_said: false }),
            ("Arduino DC motor with 2 buttons", Goal::TwoButtons),
            ("one button turns the motor left and the other button turns it right", Goal::TwoButtons),
            ("one button makes the motor faster and another slower", Goal::FasterByAPress),
            ("turn the motor one way for 1 second and the other way for 1 second", Goal::BothWays { each: 1000, is_said: true }),
            ("turn the motor the other way every second", Goal::BothWays { each: 1000, is_said: true }),
            ("dc motor speed from the serial monitor", Goal::Typed),
            ("increase and decrease the dc motor speed with two push buttons", Goal::FasterByAPress),
        ] {
            assert_eq!(goal_in(asked), Some(wanted), "{asked}");
        }
    }

    #[test]
    fn another_question_about_a_motor_is_left_alone() {
        for asked in [
            "my dc motor does not reverse",
            "which transistor for a dc motor",
            "servo motor left and right with two buttons",
            "turn on the motor when the button is pressed",
            "Arduino RFID with motor and limit switches",
            "what is a dc motor",
            "brushless motor speed",
            "how do I reverse a dc motor",
            "Switch that turns on both arduino and motor shield that use different power supplies",
        ] {
            assert!(goal_in(asked).is_none(), "{asked}: {:?}", goal_in(asked));
        }
    }
}
