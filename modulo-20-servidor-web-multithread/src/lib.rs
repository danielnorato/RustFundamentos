// Capítulo 20.2 & 20.3: Implementação da ThreadPool e Desligamento Gracioso (Graceful Shutdown)

use std::{
    sync::{mpsc, Arc, Mutex},
    thread,
};

pub struct ThreadPool {
    trabalhadores: Vec<Worker>,
    transmissor: Option<mpsc::Sender<Job>>,
}

type Job = Box<dyn FnOnce() + Send + 'static>;

impl ThreadPool {
    /// Cria uma nova ThreadPool.
    ///
    /// O tamanho é o número de threads no pool.
    ///
    /// # Panics
    ///
    /// A função `new` irá pânico se o tamanho for zero.
    pub fn new(tamanho: usize) -> ThreadPool {
        assert!(tamanho > 0);

        let (transmissor, receptor) = mpsc::channel();
        let receptor = Arc::new(Mutex::new(receptor));

        let mut trabalhadores = Vec::with_capacity(tamanho);

        for id in 0..tamanho {
            trabalhadores.push(Worker::new(id, Arc::clone(&receptor)));
        }

        ThreadPool {
            trabalhadores,
            transmissor: Some(transmissor),
        }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        self.transmissor.as_ref().unwrap().send(job).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.transmissor.take());

        for worker in &mut self.trabalhadores {
            println!("Desligando o trabalhador {}", worker.id);

            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
    }
}

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, receptor: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            let mensagem = receptor.lock().unwrap().recv();

            match mensagem {
                Ok(job) => {
                    println!("Trabalhador {id} pegou um trabalho; executando.");
                    job();
                }
                Err(_) => {
                    println!("Trabalhador {id} desconectado; encerrando thread.");
                    break;
                }
            }
        });

        Worker {
            id,
            thread: Some(thread),
        }
    }
}
