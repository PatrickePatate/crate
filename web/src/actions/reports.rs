use std::collections::HashMap;

use serde::Serialize;

use crate::models::{User, Vinyl, VinylView};

/// Spreadsheets run cells starting with these as formulas.
fn cell(text: &str) -> String {
    let text = if text.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{text}") } else { text.to_string() };
    if text.contains([',', '"', '\n', '\r']) { format!("\"{}\"", text.replace('"', "\"\"")) } else { text }
}

const HEADER: [&str; 20] = [
    "id", "discogs_id", "master_id", "artist", "title", "year", "label", "country", "genres", "tags", "collections", "condition", "purchase_date", "notes",
    "price_low", "price_median", "price_currency", "priced_at", "added_at", "tracklist",
];

pub fn to_csv(views: &[VinylView], collection_names: &HashMap<i64, String>) -> String {
    let opt = |v: &Option<String>| v.clone().unwrap_or_default();
    let num = |v: Option<f64>| v.map(|n| n.to_string()).unwrap_or_default();
    let mut out = HEADER.join(",") + "\n";
    for v in views {
        let b = &v.base;
        let names: Vec<&str> = v.collection_ids.iter().filter_map(|id| collection_names.get(id).map(String::as_str)).collect();
        let tracks: Vec<String> = b.tracklist.iter().map(|t| format!("{} {} {}", t.position, t.title, t.duration).trim().to_string()).collect();
        let row = [
            b.id.to_string(),
            b.discogs_id.to_string(),
            v.master_id.map(|m| m.to_string()).unwrap_or_default(),
            b.artist.clone(),
            b.title.clone(),
            b.year.map(|y| y.to_string()).unwrap_or_default(),
            opt(&b.label),
            opt(&v.country),
            b.genres.join("; "),
            v.tags.join("; "),
            names.join("; "),
            opt(&b.condition),
            opt(&b.purchase_date),
            opt(&b.notes),
            num(v.price_low),
            num(v.price_median),
            opt(&v.price_currency),
            opt(&v.priced_at),
            b.added_at.clone(),
            tracks.join(" | "),
        ];
        out += &row.iter().map(|c| cell(c)).collect::<Vec<_>>().join(",");
        out.push('\n');
    }
    out
}

/// Every record of one account, with the names of the collections each sits in.
pub async fn export_rows(user: &User) -> laravel::Result<(Vec<VinylView>, HashMap<i64, String>)> {
    use crate::models::Collection;
    let names = Collection::for_user(user).await?.into_iter().map(|c| (c.id, c.name)).collect();
    let members = Collection::memberships(user).await?;
    let mut vinyls = Vinyl::owned_by(user).order_by(Vinyl::id.asc()).get().await?;
    vinyls.sort_by_key(|v| v.id);
    let views = vinyls.iter().map(|v| v.full(members.get(&v.id).cloned().unwrap_or_default())).collect();
    Ok((views, names))
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Bucket {
    pub label: String,
    pub count: usize,
}

#[derive(Serialize, Default, Debug)]
pub struct Stats {
    pub total: usize,
    pub decades: Vec<Bucket>,
    pub genres: Vec<Bucket>,
    pub labels: Vec<Bucket>,
    pub countries: Vec<Bucket>,
    pub months: Vec<Bucket>,
    pub priced: usize,
    pub value_low: f64,
    pub value_median: f64,
    pub currency: Option<String>,
}

/// Biggest first (ties alphabetical), cut to `limit`; `chronological` buckets keep label order instead.
fn buckets(items: impl Iterator<Item = String>, limit: usize, chronological: bool) -> Vec<Bucket> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    items.for_each(|i| *counts.entry(i).or_default() += 1);
    let mut all: Vec<Bucket> = counts.into_iter().map(|(label, count)| Bucket { label, count }).collect();
    if chronological {
        all.sort_by(|a, b| a.label.cmp(&b.label));
    } else {
        all.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.label.cmp(&b.label)));
    }
    all.truncate(limit);
    all
}

pub fn stats(vinyls: &[Vinyl]) -> Stats {
    let priced: Vec<&Vinyl> = vinyls.iter().filter(|v| v.price_low.is_some() || v.price_median.is_some()).collect();
    // shortcut: the first currency seen wins; Discogs answers in the seller's one currency, so mixing needs a user change of settings.
    let currency = priced.iter().find_map(|v| v.price_currency.clone());
    let same: Vec<&&Vinyl> = priced.iter().filter(|v| v.price_currency == currency).collect();
    Stats {
        total: vinyls.len(),
        decades: buckets(vinyls.iter().filter_map(|v| v.year.filter(|y| *y > 0)).map(|y| format!("{}", y / 10 * 10)), 30, true),
        genres: buckets(vinyls.iter().flat_map(|v| v.genres.0.clone()), 12, false),
        labels: buckets(vinyls.iter().filter_map(|v| v.label.clone()), 12, false),
        countries: buckets(vinyls.iter().filter_map(|v| v.country.clone()), 12, false),
        months: buckets(vinyls.iter().map(|v| v.created_at.to_string().chars().take(7).collect()), 60, true),
        priced: same.len(),
        value_low: same.iter().map(|v| v.price_low.unwrap_or_default()).sum(),
        value_median: same.iter().map(|v| v.price_median.or(v.price_low).unwrap_or_default()).sum(),
        currency,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_cells_are_quoted_and_formulas_defused() {
        assert_eq!(cell("plain"), "plain");
        assert_eq!(cell("a,b"), "\"a,b\"");
        assert_eq!(cell("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(cell("=SUM(A1)"), "'=SUM(A1)");
    }

    #[test]
    fn buckets_sort_by_count_then_name() {
        let b = buckets(["b", "a", "b", "c"].into_iter().map(String::from), 2, false);
        assert_eq!(b, vec![Bucket { label: "b".into(), count: 2 }, Bucket { label: "a".into(), count: 1 }]);
    }
}
