/*
    this file is a hell of a nightmare to work with
    i re-written this file for like 7 times already omg
    sorry if it's janky
*/

const LINK_CONTENT_READ: u8 = 0;
const LINK_CONTENT_READ_END: u8 = 1;
const LINK_READ_LINK: u8 = 2;

struct Asterisk {
    first_count: u8,
    end_count: u8,
    first_ast_pos: usize,
    content: String,
    exist: bool
}
impl Asterisk {
    fn convert_inner_html(&self, i: &mut usize) -> String {
        match self.first_count {
            1 => {
                *i += 7;
                format!("<em>{}</em>", self.content)
            },
            2 => {
                *i += 13;
                format!("<strong>{}</strong>", self.content)
            },
            _ => {
                *i += 23;
                format!("<strong><em>{}</em></strong>", self.content)
            }
        }
    }
    fn reset(&mut self) {
        self.content.clear();
        self.first_ast_pos = usize::MAX;
        self.first_count = 0;
        self.end_count = 0;
        self.exist = false;
    }
    fn init() -> Self {
        Self {
            first_count: 0,
            end_count: 0,
            first_ast_pos: usize::MAX,
            content: String::new(),
            exist: false,
        }
    }
}
struct Backtick {
    count: u8,
    last: usize,
    content: String,
    exist: bool
}
/* enum LinkAction {
    ContentRead, // (...)
    EndContentRead, // ) <--
    LinkRead // [...]
} */
// FUCK ENUM I'M USING CONSTANT INTERPRETER
struct Link {
    content: String,
    link: String,
    p_first: usize,
    b_first: usize,
    action: u8, //LINK CONSTANT INTERPRETER
    exist: bool
}
#[derive(Clone, PartialEq)]
enum HtmlAction {
    Header(u8), // u8 is the header size like h1, h2, etc
    Paragraph,
    UnorderedLists(u8), // u8 is the layer of how deep they are
    OrderedLists
}

/* impl HtmlAction {
    pub fn unwrap(self) -> (Option<TextShapeAction>, Option<u8>) {
        match self {
            HtmlAction::Header(a, b) => (Some(a), Some(b)),
            HtmlAction::Paragraph(a) => (Some(a), None),
            HtmlAction::UnorderedLists(a, b) => (Some(a), Some(b)),
            HtmlAction::OrderedLists(a) => (Some(a), None)
        }
    }
} */
/* fn find_keyword(start: &str, end: &str, cache_words: &str, current_action: &HtmlAction) -> Option<String> {
    if cache_words.contains(start) && cache_words.contains(end) {
        if end == "" {
            if cache_words.split_once(start).unwrap().0 == "" {
                return Some(String::from(cache_words.split_once(start).unwrap().0));
            }
            return None;
        } else {
            if cache_words.split_once(start).unwrap().0 == "" && cache_words.rsplit_once(end).unwrap().0 == "" {
                return Some(String::from(cache_words.split_once(start).unwrap().1.rsplit_once(end).unwrap().1));
            }
            return None;
        }
    }
    None
} */

/* fn add_header(current_actoin: &HtmlAction, result: &mut String, is_ending: bool) {
    if is_ending {
        result.push_str(format!("</div{}>", current_actoin.clone().unwrap().1.unwrap()).as_str());
    } else {
        // i forgot what i was doing wait
    }
} */

fn asterisk_handler(i: &mut usize, v: char, cache_word: &mut String, ast_track: &mut Asterisk, do_push: &mut bool) {
    if v == '*' {
        if ast_track.exist {
            ast_track.end_count += 1; //continue this
            if ast_track.first_count == ast_track.end_count {
                *cache_word = cache_word.chars().take(ast_track.first_ast_pos).collect::<String>();
                cache_word.push_str(ast_track.convert_inner_html(i).as_str());
                ast_track.reset();
                *do_push = false;
            }
        } else {
            if ast_track.first_count == 0 {ast_track.first_ast_pos = *i - 1}
            ast_track.first_count += 1;
        }
    } else if ast_track.first_count > 0 {
        if !ast_track.exist {
            ast_track.exist = true;
        }
        ast_track.content.push(v);
    }
}

// don't mind this, it's just a function separate for readablity
//########################################################################
//########################################################################
//########################################################################

fn html_check(current_action: &mut HtmlAction, cache_word: &mut String, ast_track: &mut Asterisk) {
    match cache_word.as_str() {
        // i know there's a better way to do this but
        // i'm tired lowk
        "# " => {*current_action = HtmlAction::Header(1); cache_word.clear();},
        "## " => {*current_action = HtmlAction::Header(2); cache_word.clear();},
        "### " => {*current_action = HtmlAction::Header(3); cache_word.clear();},
        "- " => {*current_action = HtmlAction::UnorderedLists(1); cache_word.clear();},
        "    - " => {*current_action = HtmlAction::UnorderedLists(2); cache_word.clear();},
        "        - " => {*current_action = HtmlAction::UnorderedLists(3); cache_word.clear();},
        "* " => {*current_action = HtmlAction::UnorderedLists(1); ast_track.reset(); cache_word.clear();},
        "    * " => {*current_action = HtmlAction::UnorderedLists(2); ast_track.reset(); cache_word.clear();},
        "        * " => {*current_action = HtmlAction::UnorderedLists(3); ast_track.reset(); cache_word.clear();},
        _ => {
            if cache_word.contains('.') {
                if cache_word.split_once('.').unwrap().0.chars().all(|x| x.is_ascii_digit()) {
                    *current_action = HtmlAction::OrderedLists;
                    cache_word.clear();
                    ast_track.reset();
                }
            }
        }
    }
}

fn html_escape(input: &str) -> String {
    input.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace("\"", "&quot;").replace("'", "&apos;").replace("\t", "    ")
}

fn flush(current_action: &mut HtmlAction, cache_word: &mut String, result: &mut String, ast_track: &mut Asterisk, i: &mut usize) {
    match current_action {
        HtmlAction::Header(h) => {
            result.push_str(format!("<h{}>{}</h{}>",h,cache_word,h).as_str());
        },
        HtmlAction::Paragraph => {
            result.push_str(format!("<p>{}</p>",cache_word).as_str());
        }
        _ => ()
    }
    *current_action = HtmlAction::Paragraph;
    ast_track.reset();
    cache_word.clear();
    *i = 0;
}
//########################################################################
//########################################################################
//########################################################################

pub fn convert_inner_html(input: &str) -> Result<String, String> {
    let mut result = String::new();
    let mut cache_word = String::new();
    let mut current_action: HtmlAction = HtmlAction::Paragraph; //default
    let mut ast_track = Asterisk::init();
    
    // let mut ignore_char = false;
    let mut i: usize = 1;
    for v in html_escape(input).chars() {
        if v == '\r' {continue;}
        if v == '\n' {
            flush(&mut current_action, &mut cache_word, &mut result, &mut ast_track, &mut i);
        } else {
            let mut do_push = true;
            if cache_word.chars().last().unwrap_or(' ') != '\\' {
                asterisk_handler(&mut i, v, &mut cache_word, &mut ast_track, &mut do_push);
            }
            if do_push {
                cache_word.push(v);
            }
            if current_action == HtmlAction::Paragraph {
                html_check(&mut current_action, &mut cache_word, &mut ast_track);
            }
        }
        i += 1;
    }
    if cache_word.as_str() != "" {
        flush(&mut current_action, &mut cache_word, &mut result, &mut ast_track, &mut i);
    }
    Ok(result)
}