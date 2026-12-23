use super::{Client, Fixture};
use froodi::async_impl::Container;
use libtest_mimic::Trial;
use std::sync::Arc;

pub struct Suite {
    fixture: Arc<Fixture>,
    group: &'static str,
    pub cases: Vec<Trial>,
}

impl Suite {
    pub fn new(fixture: Arc<Fixture>) -> Self {
        Self {
            fixture,
            group: "",
            cases: Vec::new(),
        }
    }

    pub fn group(&mut self, name: &'static str, register: fn(&mut Self)) {
        self.group = name;
        register(self);
    }

    pub fn test<F, Fut>(&mut self, name: &str, test: F)
    where
        F: FnOnce(Client) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.container_test(name, move |container| test(Client::new(container)));
    }

    pub fn container_test<F, Fut>(&mut self, name: &str, test: F)
    where
        F: FnOnce(Container) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let name = format!("{}::{name}", self.group);
        self.cases.push(self.fixture.case(&name, test));
    }
}
