use clap::{Parser, ValueEnum};
use std::collections::HashSet;
use url::Url;

#[derive(Parser, Debug)]
#[command(name = "url-cleaner")]
#[command(about = "Strip tracking parameters from URLs", long_about = None)]
struct Args {
    /// URL to clean
    #[arg(value_name = "URL")]
    url: String,

    /// Output format
    #[arg(short, long, default_value = "clean")]
    format: OutputFormat,

    /// List of custom params to remove (in addition to defaults)
    #[arg(short, long)]
    remove: Vec<String>,
}

#[derive(Debug, Clone, ValueEnum)]
enum OutputFormat {
    /// Just the cleaned URL
    clean,
    /// JSON output
    json,
    /// Show removed params
    verbose,
}

fn get_tracking_params() -> HashSet<&'static str> {
    let mut params = HashSet::new();
    // UTM params
    params.insert("utm_source");
    params.insert("utm_medium");
    params.insert("utm_campaign");
    params.insert("utm_term");
    params.insert("utm_content");
    params.insert("utm_id");
    // Facebook
    params.insert("fbclid");
    // Google
    params.insert("gclid");
    params.insert("gclsrc");
    params.insert("dclid");
    // Microsoft
    params.insert("msclkid");
    // Twitter
    params.insert("twclid");
    // Others
    params.insert("ref");
    params.insert("ref_src");
    params.insert("ref_url");
    params.insert("mc_cid");
    params.insert("mc_eid");
    params.insert("oly_enc_id");
    params.insert("oly_anon_id");
    params.insert("vero_id");
    params.insert("vero_conv");
    params.insert("__s");
    params.insert("_hsenc");
    params.insert("_hsmi");
    params.insert("mkt_tok");
    params.insert("igshid");
    params.insert("si");
    params
}

fn clean_url(url_str: &str, extra_params: &[String]) -> (Url, Vec<String>) {
    let mut url = Url::parse(url_str).expect("Failed to parse URL");
    let mut removed: Vec<String> = Vec::new();
    
    let mut params_to_remove: HashSet<String> = get_tracking_params()
        .into_iter()
        .map(|s| s.to_lowercase())
        .collect();
    
    for param in extra_params {
        params_to_remove.insert(param.to_lowercase());
    }
    
    let mut query_pairs: Vec<(String, String)> = url.query_pairs().into_owned().collect();
    query_pairs.retain(|(key, _)| {
        let lower = key.to_lowercase();
        if params_to_remove.contains(&lower) {
            removed.push(key.clone());
            false
        } else {
            true
        }
    });
    
    if query_pairs.is_empty() {
        url.set_query(None);
    } else {
        let new_query: String = query_pairs
            .iter()
            .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
            .collect::<Vec<_>>()
            .join("&");
        url.set_query(Some(&new_query));
    }
    
    (url, removed)
}

fn main() {
    let args = Args::parse();
    
    let (clean_url, removed) = clean_url(&args.url, &args.remove);
    
    match args.format {
        OutputFormat::clean => {
            println!("{}", clean_url);
        }
        OutputFormat::json => {
            println!("{{");
            println!("  \"original\": \"{}\",", args.url);
            println!("  \"clean\": \"{}\",", clean_url);
            if removed.is_empty() {
                println!("  \"removed\": []");
            } else {
                println!("  \"removed\": [");
                for (i, param) in removed.iter().enumerate() {
                    if i < removed.len() - 1 {
                        println!("    \"{}\",", param);
                    } else {
                        println!("    \"{}\"", param);
                    }
                }
                println!("  ]");
            }
            println!("}}");
        }
        OutputFormat::verbose => {
            println!("Original:  {}", args.url);
            println!("Clean:     {}", clean_url);
            if !removed.is_empty() {
                println!("Removed:   {}", removed.join(", "));
            }
        }
    }
}
