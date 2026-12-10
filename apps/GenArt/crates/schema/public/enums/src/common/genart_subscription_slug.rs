use std::collections::BTreeSet;

#[cfg(test)]
use strum::EnumCount;
#[cfg(test)]
use strum::EnumIter;
use utoipa::ToSchema;

/// NB: This will be used by a variety of tables (MySQL and sqlite)!
/// Keep the max length to 16 characters.
#[cfg_attr(test, derive(EnumIter, EnumCount))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum GenArtSubscriptionSlug {
  GenArtBasic,
  GenArtPro,
  GenArtMax,
}

impl_enum_display_and_debug_using_to_str!(GenArtSubscriptionSlug);
impl_mysql_enum_coders!(GenArtSubscriptionSlug);
impl_mysql_from_row!(GenArtSubscriptionSlug);

// NB: We can derive `sqlx::Type` instead of using `impl_mysql_enum_coders`

impl GenArtSubscriptionSlug {
  pub fn to_str(&self) -> &'static str {
    match self {
      Self::GenArtBasic => "genart_basic",
      Self::GenArtPro => "genart_pro",
      Self::GenArtMax => "genart_max",
    }
  }

  pub fn from_str(s: &str) -> Result<Self, String> {
    match s {
      "genart_basic" => Ok(Self::GenArtBasic),
      "genart_pro" => Ok(Self::GenArtPro),
      "genart_max" => Ok(Self::GenArtMax),
      _ => Err(format!("invalid genart_subscription_slug: {:?}", s)),
    }
  }

  pub fn all_variants() -> BTreeSet<Self> {
    // NB: BTreeSet is sorted
    // NB: BTreeSet::from() isn't const, but not worth using LazyStatic, etc.
    BTreeSet::from([
      Self::GenArtBasic,
      Self::GenArtPro,
      Self::GenArtMax,
    ])
  }
}

#[cfg(test)]
mod tests {
  use crate::common::genart_subscription_slug::GenArtSubscriptionSlug;
  use crate::test_helpers::assert_serialization;

  mod explicit_checks {
    use super::*;

    #[test]
    fn test_serialization() {
      assert_serialization(GenArtSubscriptionSlug::GenArtBasic, "genart_basic");
      assert_serialization(GenArtSubscriptionSlug::GenArtPro, "genart_pro");
      assert_serialization(GenArtSubscriptionSlug::GenArtMax, "genart_max");
    }

    #[test]
    fn to_str() {
      assert_eq!(GenArtSubscriptionSlug::GenArtBasic.to_str(), "genart_basic");
      assert_eq!(GenArtSubscriptionSlug::GenArtPro.to_str(), "genart_pro");
      assert_eq!(GenArtSubscriptionSlug::GenArtMax.to_str(), "genart_max");
    }

    #[test]
    fn from_str() {
      assert_eq!(GenArtSubscriptionSlug::from_str("genart_basic").unwrap(), GenArtSubscriptionSlug::GenArtBasic);
      assert_eq!(GenArtSubscriptionSlug::from_str("genart_pro").unwrap(), GenArtSubscriptionSlug::GenArtPro);
      assert_eq!(GenArtSubscriptionSlug::from_str("genart_max").unwrap(), GenArtSubscriptionSlug::GenArtMax);
    }

    #[test]
    fn all_variants() {
      let mut variants = GenArtSubscriptionSlug::all_variants();
      assert_eq!(variants.len(), 3);
      assert_eq!(variants.pop_first(), Some(GenArtSubscriptionSlug::GenArtBasic));
      assert_eq!(variants.pop_first(), Some(GenArtSubscriptionSlug::GenArtPro));
      assert_eq!(variants.pop_first(), Some(GenArtSubscriptionSlug::GenArtMax));
      assert_eq!(variants.pop_first(), None);
    }
  }

  mod mechanical_checks {
    use super::*;

    #[test]
    fn variant_length() {
      use strum::IntoEnumIterator;
      assert_eq!(GenArtSubscriptionSlug::all_variants().len(), GenArtSubscriptionSlug::iter().len());
    }

    #[test]
    fn round_trip() {
      for variant in GenArtSubscriptionSlug::all_variants() {
        // Test to_str(), from_str(), Display, and Debug.
        assert_eq!(variant, GenArtSubscriptionSlug::from_str(variant.to_str()).unwrap());
        assert_eq!(variant, GenArtSubscriptionSlug::from_str(&format!("{}", variant)).unwrap());
        assert_eq!(variant, GenArtSubscriptionSlug::from_str(&format!("{:?}", variant)).unwrap());
      }
    }

    #[test]
    fn serialized_length_ok_for_database() {
      const MAX_LENGTH : usize = 16;
      for variant in GenArtSubscriptionSlug::all_variants() {
        let serialized = variant.to_str();
        assert!(serialized.len() > 0, "variant {:?} is too short", variant);
        assert!(serialized.len() <= MAX_LENGTH, "variant {:?} is too long", variant);
      }
    }
  }
}
