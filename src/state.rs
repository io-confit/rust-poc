use crate::dataaccess::dataaccess::Repo;


#[derive(Clone)]
pub struct AppContext<R: Repo> {
    pub repo: R,
}

