pub trait Summary {
    fn summary_author(&self) -> String;

    fn summarize(&self) -> String {
        format!("(Leia mais de {}...)", self.summary_author())
    }
}

pub struct SocialPost {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub repost: bool,
}

impl Summary for SocialPost {
    fn summary_author(&self) -> String {
        format!("@{}", self.username)
    }

    // summarize vem de forma padrao
}

fn main() {
    let social_post = SocialPost {
        username: "carlos".to_string(),
        content: "test content".to_string(),
        reply: true,
        repost: true
    };

    print!("{}", social_post.summarize())
}