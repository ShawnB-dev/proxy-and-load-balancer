mod backend;
mod load_balancer;
mod proxy;

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use eframe::egui;
use tokio::time::timeout;

use crate::load_balancer::LoadBalancer;
use crate::proxy::proxy;

fn main() -> Result<(), eframe::Error> {
    let lb = Arc::new(LoadBalancer::new(vec![
        "127.0.0.1:8081".to_string(),
        "127.0.0.1:8082".to_string(),
    ]));

    let lb_for_backend = Arc::clone(&lb);
    let lb_for_health = Arc::clone(&lb);

    // Spawn Tokio runtime in a background thread
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            // Health check loop
            let lb_health = lb_for_health;
            tokio::spawn(async move {
                loop {
                    for b in &lb_health.backends {
                        let alive = timeout(Duration::from_millis(500), TcpStream::connect(&b.addr)).await.is_ok();
                        b.is_alive.store(alive, Ordering::SeqCst);
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });

            // Listener loop
            let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
            loop {
                if let Ok((stream, _)) = listener.accept().await {
                    let lb_clone = Arc::clone(&lb_for_backend);
                    tokio::spawn(async move {
                        lb_clone.total_connections.fetch_add(1, Ordering::SeqCst);
                        if let Some(backend) = lb_clone.next_backend() {
                            let _ = proxy(stream, backend.addr.clone()).await;
                        }
                    });
                }
            }
        });
    });

    // Start the GUI on the main thread
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Rust Proxy Dashboard",
        options,
        Box::new(|_cc| Box::new(ProxyApp { lb })),
    )
}

struct ProxyApp {
    lb: Arc<LoadBalancer>,
}

impl eframe::App for ProxyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Proxy & Load Balancer Control Plane");
            ui.separator();
            
            ui.horizontal(|ui| {
                ui.label("Status:");
                ui.colored_label(egui::Color32::GREEN, "Running");
            });

            ui.label(format!("Total Connections: {}", self.lb.total_connections.load(Ordering::SeqCst)));
            
            ui.collapsing("Active Backends", |ui| {
                for b in &self.lb.backends {
                    ui.label(format!("• {}", b.addr));
                }
            });
        });
        ctx.request_repaint(); 
    }
}
