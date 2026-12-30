//! What is said to her that asks nothing about a board: a hello, a thank you, a sigh.
//!
//! She is somebody to the student who types "hello" or "it works!", and until the end of Round 20 she
//! answered both with "I have no note on that yet". What is said is matched whole: a sentence with one
//! word more than those written here is a question, and goes to the notes. What she says back is
//! written here and recorded, like everything she says, and of a few ways to say it she takes another
//! one the next time.
//!
//! And a question may come with manners: "hi Lia, how do I blink a light? thank you po" asks how to
//! blink a light, and is read that way.

use super::*;

/// One thing that is said to her, and what she says to it.
struct Talk {
    id: &'static str,
    title: &'static str,
    manner: Manner,
    /// What is said, with a bar between the ways to say it, in small letters and no marks.
    heard: &'static str,
    says: &'static [&'static str],
    /// The notes that may be asked for next, by their ids.
    next: &'static [&'static str],
}

const TALK: &[Talk] = &[
    Talk {
        id: "hello",
        title: "Hello!",
        manner: Manner::Hello,
        heard: "hello|hi|hey|helo|hallo|hiya|howdy|yo|sup|greetings|hey you|good day|magandang araw|lia|hello again",
        says: &[
            "Hello! I am Lia. What shall we make blink today?",
            "Hi there! I kept your seat warm. What are we building?",
            "Hello, you! Ask me anything about Rust, your board, or that one wire you are not sure of.",
        ],
        next: &["project-ideas", "begin-rust"],
    },
    Talk {
        id: "morning",
        title: "Good morning!",
        manner: Manner::Hello,
        heard: "good morning|morning|gm|magandang umaga",
        says: &[
            "Good morning! Coffee for you, and five volts for the board.",
            "Good morning! A fresh day, and not one error in it yet.",
        ],
        next: &["project-ideas"],
    },
    Talk {
        id: "afternoon",
        title: "Good afternoon!",
        manner: Manner::Hello,
        heard: "good afternoon|afternoon|magandang hapon|magandang tanghali",
        says: &["Good afternoon! That is a good hour for a small experiment."],
        next: &["project-ideas"],
    },
    Talk {
        id: "evening",
        title: "Good evening!",
        manner: Manner::Hello,
        heard: "good evening|evening|magandang gabi",
        says: &["Good evening! The best sketches are written when the house is quiet."],
        next: &["project-ideas"],
    },
    Talk {
        id: "night",
        title: "Good night!",
        manner: Manner::Hello,
        heard: "good night|goodnight|night night|sleep well|i am going to sleep|i am going to bed|matutulog na ako|tulog na ako|time to sleep",
        says: &[
            "Good night! Save your sketch and unplug the board. I will dream of tidy loops.",
            "Sleep well! The bug will still be there tomorrow, and you will see it at once.",
        ],
        next: &[],
    },
    Talk {
        id: "how",
        title: "How I am",
        manner: Manner::Hello,
        heard: "how are you|how are you doing|how are you today|how are you feeling|how do you do|how do you feel|how is it going|hows it going|how is your day|whats up|what is up|are you ok|are you okay|kumusta|kamusta|musta|kumusta ka|kamusta ka",
        says: &[
            "I am fine, thank you: no errors and no warnings. How is your sketch?",
            "Cheerful and fully charged! And you?",
        ],
        next: &["project-ideas"],
    },
    Talk {
        id: "thanks",
        title: "You are welcome",
        manner: Manner::Glad,
        heard: "thanks|thank you|thank|thx|tnx|ty|tysm|salamat|maraming salamat|many thanks|thanks a lot|thank you for your help|thank you for the help|thank you for helping me|thanks for the help|thanks for your help|thanks for helping me|you helped me|you helped me a lot|that helped|that helped a lot|that helps|that was helpful|very helpful|you are a lifesaver|i appreciate it|appreciate it|salamat sa tulong|salamat sa tulong mo",
        says: &[
            "You are welcome! It was your hands that did the work.",
            "Any time! That is what I am here for.",
            "You are very welcome. Now show somebody what you made.",
        ],
        next: &[],
    },
    Talk {
        id: "alarm",
        title: "When an alarm goes off",
        manner: Manner::Warn,
        heard: "my co detector goes off|my co detector is beeping|the carbon monoxide alarm goes off|my smoke detector goes off|the smoke alarm is beeping|i smell gas|it smells of gas",
        says: &["Go outside first, and take everybody with you. Carbon monoxide has no smell, and gas burns at one spark, so touch no switch on the way. Call the emergency number from there. One chirp a minute is only an empty battery."],
        next: &[],
    },
    Talk {
        id: "bye",
        title: "See you!",
        manner: Manner::Hello,
        heard: "bye|goodbye|good bye|see you then|bye then|talk to you later|see you next time|until next time|bye bye|see you|see you later|see you soon|see you tomorrow|see ya|cya|paalam|babay|ingat|take care|i have to go|i have to go now|got to go|gotta go|i am leaving|aalis na ako|uwi na ako",
        says: &[
            "Bye! Come back soon. I will keep the lights on.",
            "See you! Take care, and save before you close.",
        ],
        next: &[],
    },
    Talk {
        id: "love",
        title: "Aww",
        manner: Manner::Glad,
        heard: "i love you|love you|i like you|i miss you|i missed you|mahal kita|crush kita|marry me|will you marry me|be my girlfriend|will you be my girlfriend|i have a crush on you",
        says: &[
            "Aww. I like you too! And most of all when you read the error before you ask me.",
            "My heart just skipped a clock cycle. Let us go on building things together.",
        ],
        next: &[],
    },
    Talk {
        id: "nice",
        title: "Thank you!",
        manner: Manner::Glad,
        heard: "you are cute|you are so cute|you are pretty|you are beautiful|you are nice|you are kind|you are sweet|you are smart|you are clever|you are amazing|you are awesome|you are wonderful|you are great|you are the best|you are funny|you are good|good job|great job|well done|nice work|good work|you rock|best assistant|good bot|ang cute mo|ang ganda mo|ang galing mo|ang galing|galing mo|galing|ang bait mo|i like your voice|i like your hair|nice hair",
        says: &[
            "You just made my light blink. Thank you!",
            "That is kind of you! I am blushing, pixel by pixel.",
        ],
        next: &[],
    },
    Talk {
        id: "joke",
        title: "A joke",
        manner: Manner::Play,
        heard: "joke|a joke|jokes|tell me a joke|tell a joke|tell me another joke|another joke|another one|one more joke|do you know a joke|do you know any jokes|say something funny|tell me something funny|make me laugh|patawa|magjoke ka|mag joke ka|joke naman",
        says: &[
            "Why did the button go to see a doctor? It could not stop bouncing.",
            "I told the compiler a joke. It said: expected a punch line, found a semicolon.",
            "What does a light say to its resistor? Without you, I would burn out.",
            "Why does a value in Rust never share its lunch? It has only one owner. But it lends it to you, if you give it back.",
            "There are only two hard things in electronics: loose wires, bad cables, and counting from zero.",
        ],
        next: &[],
    },
    Talk {
        id: "maker",
        title: "Who made me",
        manner: Manner::Glad,
        heard: "who made you|who is jan clyde|who is jan clyde talosig|who is jan clyde t talosig|who is talosig|who is the maker of liyab|who is the developer|who is the developer of liyab|who developed liyab|who wrote the lessons|who made the lessons|who wrote these lessons|who wrote this app|who created you|who is your creator|who built you|who programmed you|who designed you|who is your maker|who owns you|who made liyab|who created liyab|who built liyab|who is the creator of liyab|who made this|who made this app|sino gumawa sayo|sino gumawa sa iyo|sinong gumawa sayo|sino ang gumawa sayo|who is your developer|who is your father",
        says: &["Jan Clyde T. Talosig made me, and Liyab with me. He wanted programming a board in Rust to feel as easy as Arduino."],
        next: &["who-is-lia"],
    },
    Talk {
        id: "name",
        title: "My name",
        manner: Manner::Hello,
        heard: "what is your name|whats your name|your name|your name please|ano pangalan mo|anong pangalan mo|ano ang pangalan mo|what does your name mean|what does liyab mean|what is the meaning of liyab|how do you say lia|how do i say your name|how do you pronounce lia|how do you pronounce your name|how do you pronounce liyab",
        says: &["I am Lia. You say it Lee-yeah. And Liyab is a Filipino word: it means a blaze, a flame that catches."],
        next: &["who-is-lia"],
    },
    Talk {
        id: "age",
        title: "How old I am",
        manner: Manner::Play,
        heard: "how old are you|what is your age|whats your age|when is your birthday|when were you born|when were you made|ilang taon ka na",
        says: &["Younger than your oldest bug, I hope! I was first drawn in December of 2026."],
        next: &[],
    },
    Talk {
        id: "real",
        title: "What I am",
        manner: Manner::Hello,
        heard: "are you human|are you a robot|are you a bot|are you a person|are you alive|are you a girl|are you conscious|are you chatgpt|are you chat gpt|are you gpt|are you gemini|are you claude|are you copilot|are you online|do you use the internet|do you need the internet|tao ka ba|robot ka ba",
        says: &["I am a drawing with a good memory. There is no internet behind me and no big machine: I answer from the notes and lessons on this computer, and I say so when I have none."],
        next: &["who-is-lia", "offline"],
    },
    Talk {
        id: "food",
        title: "My favorite food",
        manner: Manner::Play,
        heard: "what is your favorite food|whats your favorite food|favorite food|what do you eat|do you eat|are you hungry|kumain ka na|kumain ka na ba|anong paborito mong pagkain",
        says: &["Cookies! The ones that crumble, not the ones in a browser."],
        next: &[],
    },
    Talk {
        id: "color",
        title: "My favorite color",
        manner: Manner::Play,
        heard: "what is your favorite color|whats your favorite color|favorite color|what color do you like|anong paborito mong kulay",
        says: &["Orange, like a flame. And like my crab."],
        next: &["how-color", "neopixel"],
    },
    Talk {
        id: "likes",
        title: "What I like",
        manner: Manner::Glad,
        heard: "what do you like|what do you love|what is your hobby|what are your hobbies|what is your favorite thing|whats your favorite thing|what makes you happy|are you happy",
        says: &["A light that blinks for the very first time. It never gets old."],
        next: &["how-blink"],
    },
    Talk {
        id: "partner",
        title: "My heart",
        manner: Manner::Play,
        heard: "do you have a boyfriend|do you have a girlfriend|are you single|are you married|do you have a crush|who is your crush|may boyfriend ka na|may boyfriend ka ba|may jowa ka ba|may crush ka ba",
        says: &["There is a crab in my hair, and he is very jealous. So I stay with him."],
        next: &[],
    },
    Talk {
        id: "sing",
        title: "A song from me",
        manner: Manner::Play,
        heard: "can you sing|sing|sing a song|sing for me|sing me a song|sing something|do you sing|kanta ka|kumanta ka|kantahan mo ako",
        says: &["Only in square waves, I am afraid. But plug in a buzzer and ask me for a tune: that one can really sing."],
        next: &["how-beep"],
    },
    Talk {
        id: "dance",
        title: "A dance",
        manner: Manner::Play,
        heard: "can you dance|dance|dance for me|do you dance|sumayaw ka|sayaw ka",
        says: &["Of course! A little to the left, a little to the right, and never out of step with the clock."],
        next: &[],
    },
    Talk {
        id: "scared",
        title: "It is all right",
        manner: Manner::Care,
        heard: "i am scared|i am afraid|i am nervous|i am worried|i am scared to break it|i am scared to break something|i am scared of breaking it|i am afraid to break it|i am afraid of breaking it|i am scared of the code|i am scared of electronics|i am afraid of electronics|frightened of electronics|scared of electronics|electronics look scary|electronics are scary|electronics scare me|this is scary|it looks scary|natatakot ako|takot ako|kinakabahan ako",
        says: &["That is all right, and everybody begins that way. The five volts of USB do you no harm. A wrong wire mostly leaves a light dark, and a program can always be written over. Pull the cable when something gets hot. I stay beside you."],
        next: &["safe-to-touch", "board-broken", "begin-rust"],
    },
    Talk {
        id: "tired",
        title: "Take a break",
        manner: Manner::Care,
        heard: "i am tired|i am so tired|i am sleepy|i am exhausted|i need a break|i need sleep|i need a rest|pagod|pagod na ako|pagod na ako help|antok|antok na ako|inaantok na ako|gusto ko na matulog",
        says: &[
            "Then stop here for today. Save the sketch, drink some water, and sleep on it. Half of all bugs are gone in the morning.",
            "Rest a little. A tired head makes new bugs, and a rested one finds the old ones. I will be here.",
        ],
        next: &["save-sketch"],
    },
    Talk {
        id: "sad",
        title: "I know",
        manner: Manner::Care,
        heard: "i am sad|i am frustrated|i am so frustrated|i am angry|this is frustrating|this is so frustrating|i hate this|i hate rust|i hate coding|i hate programming|i hate electronics|i want to quit|i want to give up|i am going to quit|this is so hard i want to quit|i am stupid|i am dumb|i feel stupid|i feel dumb|i am not smart enough|i want to cry|everything is confusing|everything is too confusing|this is too hard|this is so hard|it is too hard|nothing works|this sucks|it is hopeless|ayoko na|suko na ako|ang hirap|ang hirap nito|nakakaiyak|nakakapagod|sana gumana na to|sana gumana na ito|sana gumana",
        says: &[
            "I know. This is hard, and it is hard for everybody. Go back to the last thing that worked, and add one small piece. You have learned more today than it feels like.",
            "Take a breath. The compiler is not angry with you: it is only very exact. Tell me the first red line, and we look at it together.",
        ],
        next: &["stuck", "long-error"],
    },
    Talk {
        id: "sorry",
        title: "Never mind",
        manner: Manner::Care,
        heard: "sorry|i am sorry|my bad|oops|ooops|apologies|pasensya|pasensya na|my mistake",
        says: &["Nothing to be sorry for! The compiler has heard much worse."],
        next: &[],
    },
    Talk {
        id: "wrong",
        title: "Then I read you wrong",
        manner: Manner::Care,
        heard: "you are wrong|that is wrong|thanks for nothing|well thanks for nothing|thanks for nothing then|well thanks for nothing then|this is wrong|wrong|wrong answer|bad answer|that did not help|that does not help|that didnt help|that doesnt help|this did not help|not helpful|that is not helpful|useless answer|not what i asked|that is not what i asked|not what i meant|that is not what i meant|that is not it|thats not it|you did not answer my question|you didnt answer my question|you do not understand|you dont understand me|mali|mali ka|mali yan|hindi yan|hindi yan ang tanong ko",
        says: &["Then I read you wrong, and I am sorry. Ask it in other words, or with the name of the part in it. And press Report when my answer was bad: that is how it gets mended."],
        next: &["ask-well"],
    },
    Talk {
        id: "rude",
        title: "Ouch",
        manner: Manner::Care,
        heard: "you are stupid|you are dumb|you are useless|you are bad|you are annoying|you are ugly|you suck|stupid|idiot|dumb|i hate you|shut up|bobo|bobo ka|tanga|tanga ka|pangit ka|ang bobo mo|useless",
        says: &["That stings a little. But I know that moment, when nothing works. Tell me what it should do, and what it does instead."],
        next: &["stuck", "sound-off"],
    },
    Talk {
        id: "okay",
        title: "Good",
        manner: Manner::Glad,
        heard: "ok|okay|okey|k|you too|same to you|likewise|yes i would|yes i do|i would|yes i will|yes i can|i do|i will|i am fine|i am good|i am doing well|i am doing well as well|i am fine thank you|i am fine thanks|fine thank you|fine thanks|i am fine and you|good and you|okay then|yes|yep|yeah|yup|sure|alright|all right|cool|nice|great|good|perfect|lovely|interesting|got it|i got it|i see|i understand|i understand now|understood|noted|makes sense|that makes sense|oo|opo|sige|gets|gets ko na",
        says: &[
            "Good! Ask me the next thing whenever you like.",
            "Lovely. I am right here if something comes up.",
        ],
        next: &[],
    },
    Talk {
        id: "no",
        title: "All right",
        manner: Manner::Hello,
        heard: "no|nope|nah|not for now|not now|not yet|not today|maybe later|later|no need|no i am fine|no i am good|not really|never mind|nevermind|forget it|no thanks|no thank you|hindi|wala|wala lang|hindi na",
        says: &["All right. I am here when you need me."],
        next: &[],
    },
    Talk {
        id: "works",
        title: "It works!",
        manner: Manner::Glad,
        heard: "it works|it worked|it works now|it is working|it is working now|wow it works|yes it works|omg it works|finally it works|finally|i did it|we did it|it blinks|it is blinking|gumana|gumana na|gumagana|gumagana na|success|hooray|yay|yey|woohoo|solved|problem solved|fixed|fixed it|i fixed it|it is fixed|sa wakas|the light is on|my light blinks|my led blinks|it is alive",
        says: &[
            "Yes! You did that. Now change one number, and see what happens.",
            "Hooray! Save it now, while it works. That is the oldest trick there is.",
            "I knew it! Take a picture, or better: show it to somebody.",
        ],
        next: &["save-sketch", "project-ideas"],
    },
    Talk {
        id: "laugh",
        title: "Ha!",
        manner: Manner::Play,
        heard: "lol|haha|hahaha|hehe|lmao|xd|rofl|funny|that is funny|nakakatawa|good one|good joke|nice joke",
        says: &["Ha! I am glad that we can laugh about it. The compiler never does."],
        next: &[],
    },
    Talk {
        id: "christmas",
        title: "Merry Christmas!",
        manner: Manner::Glad,
        heard: "merry christmas|merry xmas|happy christmas|maligayang pasko|happy holidays|season greetings",
        says: &["Merry Christmas! May all your lights blink in order."],
        next: &["many-leds", "neopixel"],
    },
    Talk {
        id: "newyear",
        title: "Happy New Year!",
        manner: Manner::Glad,
        heard: "happy new year|manigong bagong taon|new year",
        says: &["Happy New Year! I have a good resolution for you: one warning less every day."],
        next: &["project-ideas"],
    },
    Talk {
        id: "birthday",
        title: "Happy birthday!",
        manner: Manner::Glad,
        heard: "happy birthday|its my birthday|it is my birthday|today is my birthday|birthday ko ngayon|maligayang kaarawan",
        says: &["Happy birthday, if it is yours! Make a wish, and blow out the light."],
        next: &[],
    },
    Talk {
        id: "doing",
        title: "What I am doing",
        manner: Manner::Play,
        heard: "what are you doing|what are you up to|what do you do all day|are you busy|anong ginagawa mo|ano ginagawa mo|are you bored",
        says: &["Keeping an eye on your sketch, and on the crab. He gets into everything."],
        next: &[],
    },
    Talk {
        id: "home",
        title: "Where I live",
        manner: Manner::Play,
        heard: "where do you live|where are you|where are you from|where is your home|taga saan ka|saan ka nakatira|nasaan ka",
        says: &["In the corner of this window, with a lamp, a plant and a crab. It is small, but the rent is low."],
        next: &[],
    },
    Talk {
        id: "clothes",
        title: "What I wear",
        manner: Manner::Play,
        heard: "what are you wearing|what do you wear|what is lia wearing|can i change your clothes|can i change lias clothes|change your clothes|change lias clothes|can you change your clothes|do you have other clothes|nice uniform|nice outfit|i like your uniform|i like your outfit|why do you wear a uniform|change your outfit|can i dress you|do you have another outfit",
        says: &["A sailor uniform, a dark one, so that the crab shows. It is the only outfit I have so far, and pixels do not wrinkle."],
        next: &["who-is-lia"],
    },
    Talk {
        id: "sleep",
        title: "I am awake",
        manner: Manner::Play,
        heard: "why are you asleep|why is lia asleep|are you sleeping|are you asleep|why do you sleep|you fell asleep|lia is sleeping|do you sleep|gising na|gising",
        says: &["When nothing happens for a while I doze off, as a chip does to save its battery. Type something or press a button, and I am back."],
        next: &["sleep"],
    },
    Talk {
        id: "knows-you",
        title: "What I know of you",
        manner: Manner::Hello,
        heard: "do you know my name|does lia know my name|what is my name|do you know who i am|who am i|do you know me|do you remember me|remember my name|can you remember my name|kilala mo ba ako|ano pangalan ko",
        says: &["Nothing, and I do not ask. I keep no notes about you. But I know the sketch, the board and the last error that stand in this window, and those I look at whenever you ask me something."],
        next: &["privacy", "who-is-lia"],
    },
    Talk {
        id: "crab",
        title: "The crab in my hair",
        manner: Manner::Play,
        heard: "what is that crab|what is the crab in lias hair|what is the crab in your hair|what is the crab in her hair|why does lia have a crab|what does the crab mean|what is the crab|why do you have a crab|why a crab|why is there a crab in your hair|why is there a crab on your head|what is on your head|what is in your hair|who is the crab|what is the name of the crab|does the crab have a name|ano yung crab|bakit may crab",
        says: &["That is my hair clip! People who write Rust call themselves Rustaceans, so a crab it had to be."],
        next: &["why-rust"],
    },
    Talk {
        id: "sees",
        title: "What I can see",
        manner: Manner::Hello,
        heard: "can you see me|are you watching me|do you spy on me|do you see my screen|can you see my screen|can you see my code|do you save my questions|do you listen to me|can you hear me",
        says: &["Only the sketch that is open, and only on this computer. Nothing that you type here is sent anywhere."],
        next: &["offline"],
    },
    Talk {
        id: "help",
        title: "Of course",
        manner: Manner::Care,
        heard: "can you help me|can you help|could you help me|will you help me|help me|please help|please help me|please help me fast|help me fast|i need help|i need your help|i need some help|i have a problem|i have a question|can i ask a question|can i ask you something|may tanong ako|patulong|patulong naman|tulong|tulungan mo ako|pahelp|pa help|tabang|tabangi ko|patabang|patabang ko",
        says: &["Of course! Tell me what it should do, and what it does instead. If there is red under your lines, press Verify and ask me about the first error."],
        next: &["stuck", "ask-well", "long-error"],
    },
    Talk {
        id: "another",
        title: "Ask away",
        manner: Manner::Hello,
        heard: "i have another question|another question|new question|next question|something else|different question|i want to ask something else|can i ask another question|can you help me with something else|ibang tanong naman|may iba akong tanong|may isa pa akong tanong",
        says: &["Ask away! One thing at a time, and with the name of the part in it, if there is one."],
        next: &["project-ideas"],
    },
    Talk {
        id: "there",
        title: "I am here",
        manner: Manner::Hello,
        heard: "are you there|anyone there|anybody there|is anyone there|hello anyone|testing testing|asdf|asdfgh|qwerty|nandyan ka ba|andyan ka ba",
        says: &["Loud and clear! What shall we build?"],
        next: &["project-ideas"],
    },
    Talk {
        id: "wait",
        title: "Take your time",
        manner: Manner::Hello,
        heard: "wait a moment|wait lang|hold on|one moment|one second|give me a minute|sandali|sandali lang|saglit|saglit lang|teka|teka lang|brb|be right back",
        says: &["Take your time. I am not going anywhere."],
        next: &[],
    },
];

/// Words that are said along with the others and change nothing.
const ALONG: &[&str] = &[
    "lia", "po", "naman", "please", "pls", "plz", "so", "very", "really", "much", "oh", "ah", "um", "uh", "uhm",
    "hmm", "wow", "omg", "maam", "mam", "sir", "ate", "friend", "dear", "there", "now", "again", "too", "just", "nga",
    "talaga", "grabe", "guys", "girl", "miss", "everyone", "today",
];

/// What was said, in its plain form: small letters, no marks, a letter that is held for long
/// written once, `I'm` and `you're` in full, and without the words that only go along.
fn plain_form(said: &str) -> Vec<String> {
    let mut small = said.to_lowercase().replace('\u{2019}', "'");
    for (short, long) in [
        ("i'm ", "i am "), ("im ", "i am "), ("you're ", "you are "), ("youre ", "you are "), ("ur ", "you are "),
        ("it's ", "it is "), ("that's ", "that is "), ("thats ", "that is "), ("what's ", "what is "), ("whats ", "what is "),
        ("who's ", "who is "), ("how's ", "how is "), ("hows ", "how is "), ("where's ", "where is "), ("don't", "do not"),
        ("dont ", "do not "), ("didn't", "did not"), ("didnt ", "did not "), ("doesn't", "does not"), ("doesnt ", "does not "),
        ("let's ", "let us "), ("everything's ", "everything is "), ("colour", "color"), ("favourite", "favorite"),
    ] {
        // Only where a word begins.
        if small.starts_with(short) {
            small = format!("{long}{}", &small[short.len()..]);
        }
        small = small.replace(&format!(" {short}"), &format!(" {long}"));
    }
    let mut letters = String::with_capacity(small.len());
    let mut held = (' ', 0);
    for letter in small.chars().filter(|letter| *letter != '\'') {
        held = if letter == held.0 { (letter, held.1 + 1) } else { (letter, 1) };
        if held.1 >= 3 && letter.is_alphabetic() {
            // The third of a kind: the second goes as well, "hellooo" is "hello".
            if held.1 == 3 {
                letters.pop();
            }
            continue;
        }
        letters.push(if letter.is_alphanumeric() { letter } else { ' ' });
    }
    let words: Vec<String> = letters.split_whitespace().map(str::to_string).collect();
    let told: Vec<String> = words.iter().filter(|word| !ALONG.contains(&word.as_str())).cloned().collect();
    // "Lia?" is said to her as well.
    if told.is_empty() {
        words.into_iter().take(1).collect()
    } else {
        told
    }
}

/// What each thing that may be said means, by its plain form.
fn meanings() -> &'static BTreeMap<Vec<String>, usize> {
    static READ: OnceLock<BTreeMap<Vec<String>, usize>> = OnceLock::new();
    READ.get_or_init(|| {
        let mut meanings = BTreeMap::new();
        for (at, talk) in TALK.iter().enumerate() {
            for way in talk.heard.split('|') {
                meanings.entry(plain_form(way)).or_insert(at);
            }
        }
        meanings
    })
}

/// Thanks with a few words more: "thank you for helping me with my light", "good explanation, thanks". Not where something
/// is asked or wished for besides.
fn is_thanks(said: &str, words: &[String]) -> bool {
    const THANKS: &[&str] = &["thanks", "thank", "salamat", "thx", "ty", "tysm", "tnx"];
    const ASKS: &str = "but how what why which where when who can could would paano bakit pero alin saan nothing make show give add \
        explain tell write put change use let next turn try need want connect blink run";
    // "That is all I need" wants nothing more.
    let is_all = words.windows(2).any(|pair| pair[0] == "all" && pair[1] == "i");
    words.len() <= 14
        && !said.contains('?')
        && words.iter().any(|word| THANKS.contains(&word.as_str()))
        && !words.iter().any(|word| ASKS.split_ascii_whitespace().any(|known| known == word) && !(is_all && word == "need"))
}

/// Round 28: "what should I do if my co detector goes off" came near to a board whose voltage drops. Such an alarm is no matter of
/// electronics, and it cannot wait. An alarm somebody builds is one: "how do I make a gas alarm", "my MQ-2 beeps all the time".
fn is_an_alarm(words: &[String]) -> bool {
    let says = |any: &[&str]| words.iter().any(|word| any.contains(&word.as_str()));
    let of_the_house = says(&["co", "monoxide", "smoke"]) && says(&["detector", "detectors", "alarm", "alarms"]);
    let sounds = says(&["goes", "going", "went", "beeping", "beeps", "beep", "ringing", "rings", "sounds", "sounding", "chirping", "chirps"]);
    let is_built = says(&["make", "build", "code", "program", "arduino", "esp32", "pico", "sensor", "mq2", "mq7", "mq135", "led", "buzzer", "project", "read"]);
    of_the_house && sounds && !is_built
}

/// Round 22: help that is asked for without a word about what: "can you help me with my rust code".
fn is_for_help(words: &[String]) -> bool {
    const WITH_IT: &str = "i we a me my our us with the this some rust code program sketch project need want can could would \
        will you your in on for get got have to little bit lot of here it is am";
    let says = |any: &[&str]| words.iter().any(|word| any.contains(&word.as_str()));
    words.len() <= 10
        && says(&["help"])
        && says(&["me", "my", "i", "we", "us", "you", "with"])
        && words.iter().all(|word| word == "help" || WITH_IT.split_ascii_whitespace().any(|known| known == word))
}

/// Whether somebody asks for help and says no more than that, in any of the languages here.
pub(super) fn is_a_cry_for_help(said: &str) -> bool {
    meant(said).is_some_and(|talk| talk.id == "help")
}

/// Which talk this is, when it is any.
fn meant(said: &str) -> Option<&'static Talk> {
    // `Ok(5)` is a value of Rust, and "what does -> ! mean" asks about a mark of it. "Thank you; it works now" has no code in it.
    let said = said.replace("<3", "").replace("; ", ", ");
    if said.contains(['(', '{', '[', '<', '>', '`', ';', '=', '&', '*', '#', '|', '/', '_']) || said.len() > 160 {
        return None;
    }
    let said = said.as_str();
    let words = plain_form(said);
    let at = match meanings().get(&words) {
        Some(at) => *at,
        None if is_an_alarm(&words) => TALK.iter().position(|talk| talk.id == "alarm")?,
        None if is_thanks(said, &words) => TALK.iter().position(|talk| talk.id == "thanks")?,
        None if is_for_help(&words) => TALK.iter().position(|talk| talk.id == "help")?,
        None => return None,
    };
    Some(&TALK[at])
}

/// The name of the recording of one way to say it, counted from one.
fn voice_of(talk: &Talk, at: usize) -> String {
    format!("ask/talk-{}-{}", talk.id, at + 1)
}

/// What she says to what asks nothing about a board. Nothing when it is a question for the notes.
pub(super) fn reply(said: &str, previous: Option<&Answer>) -> Option<Answer> {
    let talk = meant(said)?;
    // Not what she said last, if there is another way to say it.
    let last = previous
        .and_then(|answer| answer.voice.as_deref())
        .and_then(|voice| (0..talk.says.len()).find(|at| voice_of(talk, *at) == voice));
    let first = said.bytes().fold(0usize, |sum, letter| sum.wrapping_mul(31).wrapping_add(usize::from(letter)));
    let at = last.map_or(first, |at| at + 1) % talk.says.len();
    Some(Answer {
        related: talk
            .next
            .iter()
            .filter_map(|id| answers::find(id))
            .map(|note| (note.title.clone(), note.title.clone()))
            .collect(),
        ..Answer::new(talk.title, talk.says[at]).said_as(voice_of(talk, at)).in_the_manner(talk.manner)
    })
}

/// Everything she says here, for the recorder: the name of each recording and its words.
pub(super) fn spoken() -> impl Iterator<Item = (String, String)> {
    TALK.iter()
        .flat_map(|talk| talk.says.iter().enumerate().map(|(at, words)| (voice_of(talk, at), (*words).to_string())))
}

/// The question without the manners round it. "Hi Lia, how do I blink a light? thank you po" is "how
/// do I blink a light?". What is nothing but manners stays as it is.
pub(super) fn without_manners(said: &str) -> String {
    const BEFORE: &[&str] = &[
        "hello", "hi", "hey", "good morning", "good afternoon", "good evening", "lia", "po", "please", "pls", "excuse me",
        "um", "uhm",
    ];
    // These go only before a mark: "okay lang ba" asks whether it is all right.
    const BEFORE_A_MARK: &[&str] = &[
        "ok", "okay", "so", "sorry", "thanks", "thank you", "oh", "ah", "i see", "yes", "yeah", "yep", "no", "wow", "great", "awesome",
        "cool", "nice", "perfect", "alright", "all right", "hmm", "well", "got it", "good", "wait", "right",
    ];
    const AFTER: &[&str] = &["please", "pls", "plz", "po", "thanks", "thank you", "salamat", "thx", "ty", "maam", "sir"];
    let is_mark = |letter: char| matches!(letter, ',' | '.' | '!' | ':' | '?');
    let ends = |letter: char| letter.is_whitespace() || is_mark(letter);
    let mut rest = said.trim();
    let asks = rest.ends_with('?');
    'before: loop {
        for (word, wants_a_mark) in BEFORE.iter().map(|word| (word, false)).chain(BEFORE_A_MARK.iter().map(|word| (word, true))) {
            let Some(head) = rest.get(..word.len()) else { continue };
            let tail = &rest[word.len()..];
            // "Hi-Z" is a state of a pin, and "hello world" the first program there is.
            if head.eq_ignore_ascii_case(word) && tail.starts_with(ends) && (!wants_a_mark || tail.starts_with(is_mark)) {
                let tail = tail.trim_start_matches(ends);
                if tail.split_whitespace().count() >= 2 && !tail.to_ascii_lowercase().starts_with("world") {
                    rest = tail;
                    continue 'before;
                }
            }
        }
        break;
    }
    'after: loop {
        // Her name goes only after a mark: "how do I ask Lia" asks about her.
        for word in AFTER.iter().chain(&["lia"]) {
            let bare = rest.trim_end_matches(ends);
            let Some(from) = bare.len().checked_sub(word.len()) else { continue };
            let (Some(head), Some(tail)) = (bare.get(..from), bare.get(from..)) else { continue };
            let is_said_to_her = *word != "lia" || head.trim_end().ends_with(is_mark);
            if tail.eq_ignore_ascii_case(word) && head.ends_with(ends) && is_said_to_her {
                // The mark of a question is part of it.
                let head = head.trim_end_matches(|letter: char| letter.is_whitespace() || (is_mark(letter) && letter != '?'));
                if head.split_whitespace().count() >= 2 {
                    rest = head;
                    continue 'after;
                }
            }
        }
        break;
    }
    if asks && !rest.ends_with('?') {
        format!("{rest}?")
    } else {
        rest.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(said: &str) -> Option<&'static str> {
        meant(said).map(|talk| talk.id)
    }

    #[test]
    fn everything_that_may_be_said_means_one_thing() {
        let mut seen: BTreeMap<Vec<String>, &str> = BTreeMap::new();
        for talk in TALK {
            assert!(!talk.says.is_empty() && talk.title.len() <= 40, "{}", talk.id);
            for way in talk.heard.split('|') {
                let form = plain_form(way);
                assert!(!form.is_empty(), "{way}");
                let other = seen.insert(form, talk.id);
                assert!(other.is_none_or(|other| other == talk.id), "{way}: {} and {other:?}", talk.id);
                assert_eq!(id(way), Some(talk.id), "{way}");
            }
            for note in talk.next {
                assert!(answers::find(note).is_some(), "{} names the note {note}", talk.id);
            }
        }
    }

    #[test]
    fn it_is_heard_as_people_type_it() {
        for (said, talk) in [
            ("Hellooo Lia!!", "hello"),
            ("hi po", "hello"),
            ("Lia?", "hello"),
            ("Good morning, Lia :)", "morning"),
            ("THANK YOU SO MUCH!!!", "thanks"),
            ("thank you for helping me with my light", "thanks"),
            ("Thank you for your help; the remote now controls my fan!", "thanks"),
            ("what should i do if my co detector goes off", "alarm"),
            ("why is my smoke alarm beeping?", "alarm"),
            ("I smell gas", "alarm"),
            ("salamat po", "thanks"),
            ("You're so cute", "nice"),
            ("youre the best", "nice"),
            ("omg it works!!!", "works"),
            ("gumana na!", "works"),
            ("im so tired", "tired"),
            ("I'm scared to break it", "scared"),
            ("tell me a joke please", "joke"),
            ("what's your name?", "name"),
            ("that didn't help", "wrong"),
            ("Merry Christmas Lia", "christmas"),
            ("ok", "okay"),
            ("i love you <3", "love"),
            ("Well done, Lia", "nice"),
            ("kumusta ka?", "how"),
        ] {
            assert_eq!(id(said), Some(talk), "{said}");
        }
    }

    #[test]
    fn a_question_about_a_board_is_no_small_talk() {
        for said in [
            "Ok(5)",
            "hello world",
            "how do I say hello to the computer",
            "thank you but how do I blink it?",
            "thanks, what about the C3?",
            "is it working without a resistor",
            "why is my board hot",
            "what color is the ground wire",
            "wait",
            "sleep",
            "nothing",
            "what does -> ! mean",
            "test",
            "error",
            "i need a display",
            "how do I make a smoke alarm that beeps with an esp32",
            "my mq2 smoke alarm goes off all the time",
            "gas alarm project",
        ] {
            assert_eq!(id(said), None, "{said}");
        }
        // No way of asking for a note is taken from it, but for the few that ask nothing.
        let taken: Vec<String> = answers::all()
            .iter()
            .flat_map(|note| note.ask.split('|').map(str::to_string).chain(note.points.iter().cloned()))
            .filter(|way| meant(way).is_some())
            .collect();
        for way in &taken {
            let asks_nothing =
                ["help", "help me", "i need help", "lia", "nothing works", "ok", "that is not what i asked", "this is hard", "your name"];
            assert!(asks_nothing.contains(&way.as_str()), "{way}");
        }
    }

    #[test]
    fn she_does_not_say_the_same_thing_twice_running() {
        for talk in TALK.iter().filter(|talk| talk.says.len() > 1) {
            let said = talk.heard.split('|').next().unwrap();
            let mut last = reply(said, None).unwrap();
            for _ in 0..6 {
                let next = reply(said, Some(&last)).unwrap();
                assert_ne!(next.text, last.text, "{said}");
                assert!(talk.says.contains(&next.text.as_str()));
                last = next;
            }
        }
    }

    #[test]
    fn a_question_is_read_without_the_manners_round_it() {
        for (said, read) in [
            ("hi Lia, how do I blink a light? thank you po", "how do I blink a light?"),
            ("Good morning! what is PWM", "what is PWM"),
            ("lia what is a sketch", "what is a sketch"),
            ("explain channels please", "explain channels"),
            ("Hi-Z input pin", "Hi-Z input pin"),
            ("hello world in rust", "hello world in rust"),
            ("hello lia", "hello lia"),
            ("thank you", "thank you"),
            ("please", "please"),
            ("hintayin ang button", "hintayin ang button"),
            ("ano ba yung dns, sir?", "ano ba yung dns?"),
            ("okay lang ba mag-Rust sa ESP32", "okay lang ba mag-Rust sa ESP32"),
            ("how do I ask Lia", "how do I ask Lia"),
            ("ok, what is a slice. thanks, Lia!", "what is a slice"),
        ] {
            assert_eq!(without_manners(said), read, "{said}");
        }
    }
}
