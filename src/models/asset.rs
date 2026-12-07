use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::BTreeMap;

fn sanitize_zero(value: f64) -> f64 {
    if value.abs() < 0.005 { 0.0 } else { value }
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Asset {
    pub id: i32,
    pub user_id: i32,
    pub ticker: String,
    pub name: String,
    pub category: String,
    pub quantity: f64,
    pub average_price: f64,
}

impl Asset {
    pub fn total_value(&self) -> f64 {
        sanitize_zero(self.quantity * self.average_price)
    }

    pub fn formatted_price(&self) -> String {
        format!("{:.2}", sanitize_zero(self.average_price))
    }

    pub fn formatted_total(&self) -> String {
        format!("{:.2}", self.total_value())
    }
}

#[derive(Debug, Deserialize)]
pub struct AssetForm {
    pub ticker: String,
    pub name: String,
    pub category: String,
    pub quantity: f64,
    pub average_price: f64,
}

impl AssetForm {
    pub fn validate(&self) -> Result<(), String> {
        if self.ticker.trim().is_empty() {
            return Err("O ticker não pode estar vazio.".to_string());
        }
        if self.name.trim().is_empty() {
            return Err("O nome do ativo não pode estar vazio.".to_string());
        }
        if !self.quantity.is_finite()
            || !self.average_price.is_finite()
            || self.quantity < 0.0
            || self.average_price < 0.0
        {
            return Err("Quantidade e preço médio devem ser números válidos maiores ou iguais a zero.".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategorySummary {
    pub category: String,
    pub total_value: f64,
    pub percentage: f64,
}

impl CategorySummary {
    pub fn formatted_total(&self) -> String {
        format!("{:.2}", sanitize_zero(self.total_value))
    }

    pub fn formatted_percentage(&self) -> String {
        format!("{:.1}", sanitize_zero(self.percentage))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioSummary {
    pub total_value: f64,
    pub total_assets: usize,
    pub categories: Vec<CategorySummary>,
}

impl PortfolioSummary {
    pub fn from_assets(assets: &[Asset]) -> Self {
        let total_value: f64 = assets.iter().map(Asset::total_value).sum();
        let mut grouped: BTreeMap<String, f64> = BTreeMap::new();

        for asset in assets {
            *grouped.entry(asset.category.clone()).or_insert(0.0) += asset.total_value();
        }

        let categories = grouped
            .into_iter()
            .map(|(category, cat_total)| {
                let percentage = if total_value > 0.0 {
                    (cat_total / total_value) * 100.0
                } else {
                    0.0
                };
                CategorySummary {
                    category,
                    total_value: sanitize_zero((cat_total * 100.0).round() / 100.0),
                    percentage: sanitize_zero((percentage * 10.0).round() / 10.0),
                }
            })
            .collect();

        Self {
            total_value: sanitize_zero((total_value * 100.0).round() / 100.0),
            total_assets: assets.len(),
            categories,
        }
    }

    pub fn formatted_total(&self) -> String {
        format!("{:.2}", sanitize_zero(self.total_value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_portfolio_summary_empty_is_positive_zero() {
        let summary = PortfolioSummary::from_assets(&[]);
        assert_eq!(summary.formatted_total(), "0.00");
        assert!(!summary.total_value.is_sign_negative());
    }

    #[test]
    fn test_portfolio_summary_calculation() {
        let assets = vec![
            Asset {
                id: 1,
                user_id: 1,
                ticker: "PETR4".to_string(),
                name: "Petrobras".to_string(),
                category: "Ações".to_string(),
                quantity: 100.0,
                average_price: 38.50,
            },
            Asset {
                id: 2,
                user_id: 1,
                ticker: "HGLG11".to_string(),
                name: "CSHG Logística".to_string(),
                category: "FIIs".to_string(),
                quantity: 10.0,
                average_price: 165.00,
            },
        ];

        let summary = PortfolioSummary::from_assets(&assets);
        assert_eq!(summary.total_assets, 2);
        assert_eq!(summary.total_value, 5500.0);
        insta::assert_json_snapshot!(summary);
    }

    #[test]
    fn test_asset_form_validation() {
        let invalid = AssetForm {
            ticker: "".to_string(),
            name: "Tesouro Selic".to_string(),
            category: "Renda Fixa".to_string(),
            quantity: 1.0,
            average_price: 100.0,
        };
        assert!(invalid.validate().is_err());

        let negative = AssetForm {
            ticker: "VALE3".to_string(),
            name: "Vale".to_string(),
            category: "Ações".to_string(),
            quantity: -5.0,
            average_price: 60.0,
        };
        assert!(negative.validate().is_err());
    }
}