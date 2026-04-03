use std::thread;
use clap::Parser;
use prometheus::{Encoder, Gauge, TextEncoder};
use solaredge_modbus::TcpClient;
use tiny_http::{Header, Response, Server};

struct Metrics {
    ac_current: Gauge,
    ac_current_a: Gauge,
    ac_current_b: Gauge,
    ac_current_c: Gauge,
    ac_voltage_ab: Gauge,
    ac_voltage_bc: Gauge,
    ac_voltage_ca: Gauge,
    ac_voltage_an: Gauge,
    ac_voltage_bn: Gauge,
    ac_voltage_cn: Gauge,
    ac_power: Gauge,
    ac_frequency: Gauge,
    ac_va: Gauge,
    ac_var: Gauge,
    power_factor: Gauge,
    energy_wh: Gauge,
    dc_current: Gauge,
    dc_voltage: Gauge,
    dc_power: Gauge,
    temp_sink: Gauge,
}

impl Metrics {
    fn register() -> Self {
        Self {
            ac_current: prometheus::register_gauge!(
                "modbus_ac_current",
                "Amps AC Total Current value"
            ).unwrap(),
            ac_current_a: prometheus::register_gauge!(
                "modbus_ac_current_a",
                "Amps AC Phase A Current value"
            ).unwrap(),
            ac_current_b: prometheus::register_gauge!(
                "modbus_ac_current_b",
                "Amps AC Phase B Current value"
            ).unwrap(),
            ac_current_c: prometheus::register_gauge!(
                "modbus_ac_current_c",
                "Amps AC Phase C Current value"
            ).unwrap(),
            ac_voltage_ab: prometheus::register_gauge!(
                "modbus_ac_voltage_ab",
                "Volts AC Phase AB Voltage value"
            ).unwrap(),
            ac_voltage_bc: prometheus::register_gauge!(
                "modbus_ac_voltage_bc",
                "Volts AC Phase BC Voltage value"
            ).unwrap(),
            ac_voltage_ca: prometheus::register_gauge!(
                "modbus_ac_voltage_ca",
                "Volts AC Phase CA Voltage value"
            ).unwrap(),
            ac_voltage_an: prometheus::register_gauge!(
                "modbus_ac_voltage_an",
                "Volts AC Voltage Phase A to N value"
            ).unwrap(),
            ac_voltage_bn: prometheus::register_gauge!(
                "modbus_ac_voltage_bn",
                "Volts AC Voltage Phase B to N value"
            ).unwrap(),
            ac_voltage_cn: prometheus::register_gauge!(
                "modbus_ac_voltage_cn",
                "Volts AC Voltage Phase C to N value"
            ).unwrap(),
            ac_power: prometheus::register_gauge!(
                "modbus_ac_power",
                "Watts AC Power value"
            ).unwrap(),
            ac_frequency: prometheus::register_gauge!(
                "modbus_ac_frequency",
                "Hertz AC Frequency value"
            ).unwrap(),
            ac_va: prometheus::register_gauge!(
                "modbus_ac_va",
                "VA Apparent Power"
            ).unwrap(),
            ac_var: prometheus::register_gauge!(
                "modbus_ac_var",
                "VAR Reactive Power"
            ).unwrap(),
            power_factor: prometheus::register_gauge!(
                "modbus_power_factor",
                "Power Factor"
            ).unwrap(),
            energy_wh: prometheus::register_gauge!(
                "modbus_energy_wh",
                "WattHours AC Lifetime Energy production"
            ).unwrap(),
            dc_current: prometheus::register_gauge!(
                "modbus_dc_current",
                "Amps DC Current value"
            ).unwrap(),
            dc_voltage: prometheus::register_gauge!(
                "modbus_dc_voltage",
                "Volts DC Voltage value"
            ).unwrap(),
            dc_power: prometheus::register_gauge!(
                "modbus_dc_power",
                "Watts DC Power value"
            ).unwrap(),
            temp_sink: prometheus::register_gauge!(
                "modbus_temp_sink",
                "Degrees Celsius Sink Temperature"
            ).unwrap(),
        }
    }

    fn update(&self, client: &mut TcpClient) {
        let exit_with_error = |e| {
            eprintln!("Error while reading value: {}", e);
            std::process::exit(1);
        };

        self.ac_current.set(client.ac_current().unwrap_or_else(exit_with_error));
        self.ac_current_a.set(client.ac_current_a().unwrap_or_else(exit_with_error));
        self.ac_current_b.set(client.ac_current_b().unwrap_or_else(exit_with_error));
        self.ac_current_c.set(client.ac_current_c().unwrap_or_else(exit_with_error));
        self.ac_voltage_ab.set(client.ac_voltage_ab().unwrap_or_else(exit_with_error));
        self.ac_voltage_bc.set(client.ac_voltage_bc().unwrap_or_else(exit_with_error));
        self.ac_voltage_ca.set(client.ac_voltage_ca().unwrap_or_else(exit_with_error));
        self.ac_voltage_an.set(client.ac_voltage_an().unwrap_or_else(exit_with_error));
        self.ac_voltage_bn.set(client.ac_voltage_bn().unwrap_or_else(exit_with_error));
        self.ac_voltage_cn.set(client.ac_voltage_cn().unwrap_or_else(exit_with_error));
        self.ac_power.set(client.ac_power().unwrap_or_else(exit_with_error));
        self.ac_frequency.set(client.ac_frequency().unwrap_or_else(exit_with_error));
        self.ac_va.set(client.ac_va().unwrap_or_else(exit_with_error));
        self.ac_var.set(client.ac_var().unwrap_or_else(exit_with_error));
        self.power_factor.set(client.power_factor().unwrap_or_else(exit_with_error));
        self.energy_wh.set(client.energy_wh().unwrap_or_else(exit_with_error));
        self.dc_current.set(client.dc_current().unwrap_or_else(exit_with_error));
        self.dc_voltage.set(client.dc_voltage().unwrap_or_else(exit_with_error));
        self.dc_power.set(client.dc_power().unwrap_or_else(exit_with_error));
        self.temp_sink.set(client.temp_sink().unwrap_or_else(exit_with_error));
    }
}

#[derive(Parser, Debug)]
struct Args {
    /// Hostname or IP address of the SolarEdge device
    #[arg(long)]
    host: String,

    /// Port of the SolarEdge device
    #[arg(short, long, default_value = "1502")]
    port: u16,

    /// Device ID of the SolarEdge device
    #[arg(short, long, default_value = "1")]
    device_id: u8,

    /// Port to serve metrics on
    #[arg(short, long, default_value = "9092")]
    metrics_port: u16,
}

fn main() {
    let args = Args::parse();

    let metrics = Metrics::register();

    thread::spawn(move || {
        let mut client = TcpClient::new(&args.host, args.port, args.device_id)
            .unwrap_or_else(|e| {
                eprintln!("Failed to connect: {}", e);
                std::process::exit(1);
            });

        loop {
            metrics.update(&mut client);
            thread::sleep(std::time::Duration::from_secs(5));
        }
    });

    let server_address = format!("0.0.0.0:{}", args.metrics_port);

    let server = Server::http(&server_address).unwrap_or_else(|e| {
        eprintln!("Failed to start server: {}", e);
        std::process::exit(1);
    });

    println!("Listening on {}/metrics", &server_address);

    for request in server.incoming_requests() {
        let encoder = TextEncoder::new();
        let metric_families = prometheus::gather();
        let mut buffer = Vec::new();
        encoder.encode(&metric_families, &mut buffer).unwrap();
        let content_type = Header::from_bytes("Content-Type", encoder.format_type().as_bytes()).unwrap();
        let response = Response::from_data(buffer).with_header(content_type);

        if let Err(e) = request.respond(response) {
            eprintln!("Failed to send respond: {}", e);
        }
    }
}
