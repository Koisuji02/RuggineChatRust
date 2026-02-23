use sysinfo::System;
use tokio::{
    fs::OpenOptions,
    io::AsyncWriteExt,
    task::JoinHandle,
    time::{interval, Duration},
};
use tracing::{info, error};
use chrono::Utc;
use std::path::PathBuf;

pub async fn start_logging(log_path: PathBuf) -> JoinHandle<()> {
    info!("Avvio CPU logging su: {:?}", log_path);
    
    tokio::spawn(async move {
        let mut system = System::new_all();
        let mut interval_timer = interval(Duration::from_secs(120)); // 2 minuti
        
        // crea o apri file di log
        let mut file = match OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .await
        {
            Ok(f) => f,
            Err(e) => {
                error!("Errore apertura file log CPU: {}", e);
                return;
            }
        };
        
        // Scrivi header se file nuovo
        if let Ok(metadata) = tokio::fs::metadata(&log_path).await {
            if metadata.len() == 0 {
                let header = "timestamp,cpu_usage_percent,memory_used_gb,process_count\n";
                if let Err(e) = file.write_all(header.as_bytes()).await {
                    error!("Errore scrittura header log: {}", e);
                    return;
                }
            }
        }
        
        info!("CPU logging attivo - monitoraggio ogni 2 minuti");
        
        loop {
            interval_timer.tick().await;
            
            // Aggiorna informazioni sistema
            system.refresh_all();
            
            // Raccolta metriche
            let cpu_usage = system.global_cpu_info().cpu_usage();
            let memory_used = system.used_memory() as f64 / (1024.0 * 1024.0 * 1024.0); // GB
            let process_count = system.processes().len();
            let timestamp = Utc::now().to_rfc3339();
            
            // Formatta riga log
            let log_line = format!(
                "{},{:.2},{:.3},{}\n",
                timestamp, cpu_usage, memory_used, process_count
            );
            
            // Scrivi su file
            match file.write_all(log_line.as_bytes()).await {
                Ok(_) => {
                    // Forza flush su disco
                    if let Err(e) = file.flush().await {
                        error!("Errore flush log CPU: {}", e);
                    }
                }
                Err(e) => {
                    error!("Errore scrittura log CPU: {}", e);
                }
            }
            
            // Log info periodico (ogni 10 minuti)
            if Utc::now().timestamp() % 600 == 0 {
                info!(
                    "CPU: {:.1}% | RAM: {:.1}GB | Processi: {}",
                    cpu_usage, memory_used, process_count
                );
            }
        }
    })
}

pub fn get_current_metrics() -> CpuMetrics {
    let mut system = System::new_all();
    system.refresh_all();
    
    CpuMetrics {
        cpu_usage: system.global_cpu_info().cpu_usage(),
        memory_used_gb: system.used_memory() as f64 / (1024.0 * 1024.0 * 1024.0),
        memory_total_gb: system.total_memory() as f64 / (1024.0 * 1024.0 * 1024.0),
        process_count: system.processes().len(),
    }
}

#[derive(Debug, Clone)]
pub struct CpuMetrics {
    pub cpu_usage: f32,
    pub memory_used_gb: f64,
    pub memory_total_gb: f64,
    pub process_count: usize,
}