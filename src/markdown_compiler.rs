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
    exist: bool,
    link_track: Link,
    content_index: usize
}
struct AsteriskOnce {
    first_count: u8,
    end_count: u8,
    first_ast_pos: usize,
    content: String,
    exist: bool,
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
    action: u8, //LINK CONSTANT INTERPRETER
    exist: bool,
    ast_track: AsteriskOnce,
    content_index: usize
}
struct CommonLink {
    content: String,
    first_char_index: usize,
    confirm_link: bool,
    is_legacy: bool,
    potential_level: u8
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
                *i += 20;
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
        self.link_track.reset();
        self.content_index = 1;
    }
    fn init() -> Self {
        Self {
            first_count: 0,
            end_count: 0,
            first_ast_pos: usize::MAX,
            content: String::new(),
            exist: false,
            link_track: Link::init(),
            content_index: 1
        }
    }
}

impl AsteriskOnce {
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
                *i += 20;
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


impl CommonLink {
    fn init() -> Self {
        Self { content: String::new(),
            first_char_index: usize::MAX,
            confirm_link: false,
            is_legacy: false,
            potential_level: 0
        }
    }
    fn reset(&mut self) {
        self.content.clear();
        self.first_char_index = usize::MAX;
        self.confirm_link = false;
        self.is_legacy = false;
        self.potential_level = 0;
    }
    fn inner_html(&self, i: &mut usize) -> String {
        *i += 15 + self.content.chars().count();
        format!("<a href=\"{}\">{}</a>", self.content, self.content)
    }
}

impl Link {
    fn init() -> Self {
        Self {
            content: String::new(), 
            link: String::new(),
            p_first: usize::MAX,
            action: LINK_CONTENT_READ,
            exist: false,
            ast_track: AsteriskOnce::init(),
            content_index: 1
        }
    }
    fn reset(&mut self) {
        self.content.clear();
        self.link.clear();
        self.p_first = usize::MAX;
        self.action = LINK_CONTENT_READ;
        self.exist = false;
        self.ast_track.reset();
        self.content_index = 1;
    }
    fn inner_html(&mut self) -> String {
        format!("<a href=\"{}\">{}</a>", self.link, self.content)
    }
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

fn common_link_handler(i: &mut usize, v: char, cache_word: &mut String, track: &mut CommonLink, do_push: &mut bool) {
    if track.confirm_link {
        if track.is_legacy {
            match track.potential_level {
                0 => {
                    if v == '&' {
                        track.potential_level += 1;
                    } else {
                        track.potential_level = 0;
                    }
                    track.content.push(v);
                },
                1 => {
                    if v == 'g' {
                        track.potential_level += 1;
                    } else {
                        track.potential_level = 0;
                    }
                    track.content.push(v);
                },
                2 => {
                    if v == 't' {
                        track.potential_level += 1;
                    } else {
                        track.potential_level = 0;
                    }
                    track.content.push(v);
                },
                3 => {
                    if v == ';' {
                        track.content.pop();
                        track.content.pop();
                        track.content.pop();
                        cache_word.pop();
                        cache_word.pop();
                        cache_word.pop();
                        *do_push = false;
                        *i -= 4;
                        *cache_word = cache_word.chars().take(track.first_char_index).collect::<String>();
                        cache_word.push_str(track.inner_html(i).as_str());
                    } else {
                        track.potential_level = 0;
                        track.content.push(v); // ahh almost almost
                    }
                },
                _ => ()
            }
        } else if v == ' ' {
            *cache_word = cache_word.chars().take(track.first_char_index).collect::<String>();
            cache_word.push_str(track.inner_html(i).as_str());
            track.reset();
        } else {
            track.content.push(v);
        }

    } else {
        match track.potential_level {
            0 => {
                if v == 'h' { // http
                    
                    track.content.push(v);
                    track.first_char_index = *i-1;
                    track.potential_level +=1;
                } else if v == '&' { // &lt;
                    track.first_char_index = *i-1;
                    track.potential_level += 1;
                    track.is_legacy = true;
                }
            },
            1 => {
                if v == 't' {
                    track.content.push(v);
                    track.potential_level +=1;
                } else if v == 'l' && track.is_legacy {
                    track.potential_level +=1;
                } else {
                    track.reset();
                }
            },
            2 => {
                if v == 't' { // htt, &lt
                    if !track.is_legacy {
                        track.content.push(v);
                    }
                    track.potential_level +=1;
                } else {
                    track.reset();
                }
            },
            3 => {
                if v == 'p'{ // http, &lt;
                    track.content.push(v);
                    track.potential_level += 1;
                } else if v == ';' && track.is_legacy {
                    track.potential_level +=1;
                } else {
                    track.reset();
                }
            },
            4 => {
                if v == ':' { // http:, https, &lt;h
                    track.content.push(v);
                    track.potential_level += 1;
                } else if v == 'h' && track.is_legacy {
                    track.content.push(v);
                    track.potential_level += 1;
                } else if v == 's' {
                    track.content.push(v);
                    // do nothing ;P
                    // i know that this will make httpsssssss://... works but i don't care no one does that
                } else {
                    track.reset();
                }
            },
            5 => {
                if v == '/' { // http(s):/, &lt;ht
                    track.content.push(v);
                    track.potential_level += 1;
                } else if v == 't' && track.is_legacy {
                    track.content.push(v);
                    track.potential_level += 1;
                } else {
                    track.reset();
                }
            },
            6 => {
                if v == '/' { // http(s)://, &lt;htt
                    track.content.push(v);
                    track.confirm_link = true;
                } else if v == 't' && track.is_legacy {
                    track.content.push(v);
                    track.potential_level += 1;
                } else {
                    track.reset();
                }
            },
            7 => {
                if v == 'p' && track.is_legacy { // &lt;http
                    track.content.push(v);
                    track.potential_level += 1;
                } else {
                    track.reset();
                }
            },
            8 => {
                if v == ':' && track.is_legacy { // &lt;https, &lt;http:
                    track.content.push(v);
                    track.potential_level += 1;
                } else if v == 's' && track.is_legacy {
                    // do nothing again :PP
                } else {
                    track.reset();
                }
            },
            9 => {
                if v == '/' && track.is_legacy { // &lt;http:/
                    track.content.push(v);
                    track.potential_level += 1;
                } else {
                    track.reset();
                }
            },
            10 => {
                if v == '/' && track.is_legacy { // &lt;http://
                    track.content.push(v);
                    track.confirm_link = true;
                    track.potential_level = 0;
                    cache_word.remove(track.first_char_index);
                    cache_word.remove(track.first_char_index);
                    cache_word.remove(track.first_char_index);
                    cache_word.remove(track.first_char_index);
                    *i -= 4;
                } else {
                    track.reset();
                }
            },
            _ => ()
        }
    }
}

fn asterisk_handler(i: &mut usize, v: char, cache_word: &mut String, ast_track: &mut Asterisk, do_push: &mut bool) {
    if v == '*' || v == '_' {
        if ast_track.exist {
            ast_track.end_count += 1;
            if ast_track.first_count == ast_track.end_count {
                *cache_word = cache_word.chars().take(ast_track.first_ast_pos).collect::<String>();
                cache_word.push_str(ast_track.convert_inner_html(i).as_str());
                // println!("{}: {}", i, cache_word);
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
        let mut do_push = true;
        let content_index_old = ast_track.content_index;
        link_handler(&mut ast_track.content_index, v, &mut ast_track.content, &mut ast_track.link_track, &mut do_push);
        *i += ast_track.content_index - content_index_old;
        println!("ast_handler: {}", ast_track.content);
        if do_push {
            ast_track.content.push(v);
        }

        ast_track.content_index += 1;
    }
}

fn asterisk_once_handler(i: &mut usize, v: char, cache_word: &mut String, ast_track: &mut AsteriskOnce, do_push: &mut bool) {
    if v == '*' || v == '_' {
        if ast_track.exist {
            ast_track.end_count += 1;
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
        println!("ast_once_handler: {}", ast_track.content);
        ast_track.content.push(v);
    }
}

// don't mind this, it's just a function separate for readablity
//########################################################################
//########################################################################
//########################################################################

fn link_handler(i: &mut usize, v: char, cache_word: &mut String, link_track: &mut Link, do_push: &mut bool) {
    match v {
        '[' => {
            link_track.exist = true;
            link_track.p_first = *i-1;
            link_track.action = LINK_CONTENT_READ;
        },
        ']' => {
            if link_track.exist {
                link_track.action = LINK_CONTENT_READ_END;
            }
        },
        '(' => {
            if link_track.exist {
                link_track.action = LINK_READ_LINK;   
            }
        },
        ')' => {
            if link_track.exist {
                *cache_word = cache_word.chars().take(link_track.p_first).collect::<String>();
                cache_word.push_str(link_track.inner_html().as_str());
                *i += 11;
                link_track.reset();
                *do_push = false;
                
            }
        },
        _ => {
            if link_track.exist {
                match link_track.action {
                    LINK_CONTENT_READ => {
                        let mut do_push = true;
                        let content_index_old = link_track.content_index;
                        asterisk_once_handler(&mut link_track.content_index, v, &mut link_track.content, &mut link_track.ast_track, &mut do_push);
                        *i += link_track.content_index - content_index_old;
                        
                        if do_push {
                            link_track.content.push(v);
                        }
                        link_track.content_index += 1;
                    },
                    LINK_READ_LINK => {
                        link_track.link.push(v);
                    },
                    _ => ()
                }
            }
        }
    }
}

//########################################################################
//########################################################################
//########################################################################

fn html_check(current_action: &mut HtmlAction, cache_word: &mut String, ast_track: &mut Asterisk, i: &mut usize) {
    match cache_word.as_str() {
        // i know there's a better way to do this but
        // i'm tired lowk
        "# " => {*current_action = HtmlAction::Header(1); cache_word.clear(); *i-=2;},
        "## " => {*current_action = HtmlAction::Header(2); cache_word.clear(); *i-=3;},
        "### " => {*current_action = HtmlAction::Header(3); cache_word.clear(); *i-=4;},
        "- " => {*current_action = HtmlAction::UnorderedLists(1); cache_word.clear(); *i-=2;},
        "    - " => {*current_action = HtmlAction::UnorderedLists(2); cache_word.clear(); *i-=6;},
        "        - " => {*current_action = HtmlAction::UnorderedLists(3); cache_word.clear(); *i-=10;},
        "* " => {*current_action = HtmlAction::UnorderedLists(1); ast_track.reset(); cache_word.clear(); *i-=2;},
        "    * " => {*current_action = HtmlAction::UnorderedLists(2); ast_track.reset(); cache_word.clear(); *i-=6;},
        "        * " => {*current_action = HtmlAction::UnorderedLists(3); ast_track.reset(); cache_word.clear(); *i-=10;},
        _ => {
            if cache_word.contains('.') {
                let num = String::from(cache_word.split_once('.').unwrap().0);
                if num.chars().all(|x| x.is_ascii_digit()) && num.len() != 0 {
                    *current_action = HtmlAction::OrderedLists;
                    cache_word.clear();
                    ast_track.reset();
                    *i -= num.len() + 2;
                }
            }
        }
    }
}

fn html_escape(input: &str) -> String {
    input.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace("\"", "&quot;").replace("'", "&apos;").replace("\t", "    ")
}

fn flush(current_action: &mut HtmlAction, cache_word: &mut String, result: &mut String, ast_track: &mut Asterisk, i: &mut usize, link_track: &mut Link, c_track: &mut CommonLink) {
    if c_track.confirm_link && !c_track.is_legacy {
            *cache_word = cache_word.chars().take(c_track.first_char_index).collect::<String>();
            cache_word.push_str(c_track.inner_html(i).as_str());
            c_track.reset();
    }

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
    link_track.reset();
    cache_word.clear();
    *i = 0;


}
//########################################################################
//########################################################################
//########################################################################

pub fn compile(input: &str) -> Result<String, String> {
    let mut result = String::new();
    let mut cache_word = String::new();
    let mut current_action: HtmlAction = HtmlAction::Paragraph; //default
    let mut ast_track = Asterisk::init();
    let mut link_track = Link::init();
    let mut common_link_track = CommonLink::init();
    
    // let mut ignore_char = false;
    let mut i: usize = 1;
    // println!("{}",  html_escape(input));
    for v in html_escape(input).chars() {
        if v == '\r' {continue;}
        if v == '\n' {
            flush(&mut current_action, &mut cache_word, &mut result, &mut ast_track, &mut i, &mut link_track, &mut common_link_track);
        } else {
            let mut do_push = true;
            if cache_word.chars().last().unwrap_or(' ') != '\\' {
                common_link_handler(&mut i, v, &mut cache_word, &mut common_link_track, &mut do_push);
                if ast_track.first_count == 0 {
                    link_handler(&mut i, v, &mut cache_word, &mut link_track, &mut do_push);
                }
                if !link_track.exist {
                    asterisk_handler(&mut i, v, &mut cache_word, &mut ast_track, &mut do_push);
                }
                
            } else {
                if ast_track.exist {
                    ast_track.content.pop();
                    ast_track.content.push(v);
                }
                if link_track.exist {
                    link_track.content.pop();
                    link_track.content.push(v);
                }
                cache_word.pop();
                //cache word pushed below
                i -= 1;
            } 
            if do_push {
                cache_word.push(v);
            }
            if current_action == HtmlAction::Paragraph {
                html_check(&mut current_action, &mut cache_word, &mut ast_track, &mut i);
            }
        }
        i += 1;
    }
    if cache_word.as_str() != "" {
        flush(&mut current_action, &mut cache_word, &mut result, &mut ast_track, &mut i, &mut link_track, &mut common_link_track);
    }
    Ok(result)
}