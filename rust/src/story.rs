//! Dino's past, one piece per golden key. Edit, add or remove entries freely.

pub struct Memory {
    pub title: &'static str,
    /// Up to 8 lines of about 45 characters fit on the screen.
    pub lines: &'static [&'static str],
}

pub const STORY: &[Memory] = &[
    Memory {
        title: "The tag",
        lines: &[
            "The tag around my neck says 01.",
            "I looked for 02 in every room.",
            "",
            "There was never a 02.",
        ],
    },
    Memory {
        title: "The glass",
        lines: &[
            "I remember green light,",
            "and a hand on the other side of the glass.",
            "",
            "It was there every night.",
            "It was there until I fell asleep.",
        ],
    },
    Memory {
        title: "The potions",
        lines: &[
            "The green bottles taste like home.",
            "She brewed them so I could defend myself.",
            "",
            "The red ones came later.",
            "Those were not hers.",
        ],
    },
    Memory {
        title: "The robots",
        lines: &[
            "They were not built to hunt me.",
            "Their first order was: keep him safe.",
            "",
            "Then somebody changed the order.",
        ],
    },
    Memory {
        title: "The escape",
        lines: &[
            "My tube did not break by itself.",
            "She opened it, and she stayed behind",
            "to hold the door.",
            "",
            "The keys on the road are hers.",
            "She left them for me to find.",
        ],
    },
    Memory {
        title: "Subject 01",
        lines: &[
            "She did not make me in a laboratory.",
            "She found an egg under the ice,",
            "and kept it warm.",
            "",
            "I am not an experiment.",
            "I am the last dinosaur,",
            "and somebody is waiting for me.",
        ],
    },
];
