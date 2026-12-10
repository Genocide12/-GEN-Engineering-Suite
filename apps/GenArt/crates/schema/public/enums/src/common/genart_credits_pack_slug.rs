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
pub enum GenArtCreditsPackSlug {
  #[serde(rename= "genart_1000")]
  GenArt1000,
  #[serde(rename= "genart_2500")]
  GenArt2500,
  #[serde(rename= "genart_5000")]
  GenArt5000,
  #[serde(rename= "genart_10000")]
  GenArt10000,
  #[serde(rename= "genart_25000")]
  GenArt25000,
  #[serde(rename= "genart_50000")]
  GenArt50000,
}

impl_enum_display_and_debug_using_to_str!(GenArtCreditsPackSlug);
impl_mysql_enum_coders!(GenArtCreditsPackSlug);
impl_mysql_from_row!(GenArtCreditsPackSlug);

// NB: We can derive `sqlx::Type` instead of using `impl_mysql_enum_coders`

impl GenArtCreditsPackSlug {
  pub fn to_str(&self) -> &'static str {
    match self {
      Self::GenArt1000 => "genart_1000",
      Self::GenArt2500 => "genart_2500",
      Self::GenArt5000 => "genart_5000",
      Self::GenArt10000 => "genart_10000",
      Self::GenArt25000 => "genart_25000",
      Self::GenArt50000 => "genart_50000",
    }
  }

  pub fn from_str(s: &str) -> Result<Self, String> {
    match s {
      "genart_1000" => Ok(Self::GenArt1000),
      "genart_2500" => Ok(Self::GenArt2500),
      "genart_5000" => Ok(Self::GenArt5000),
      "genart_10000" => Ok(Self::GenArt10000),
      "genart_25000" => Ok(Self::GenArt25000),
      "genart_50000" => Ok(Self::GenArt50000),
      _ => Err(format!("invalid genart_credits_pack_slug: {:?}", s)),
    }
  }

  pub fn all_variants() -> BTreeSet<Self> {
    // NB: BTreeSet is sorted
    // NB: BTreeSet::from() isn't const, but not worth using LazyStatic, etc.
    BTreeSet::from([
      Self::GenArt1000,
      Self::GenArt2500,
      Self::GenArt5000,
      Self::GenArt10000,
      Self::GenArt25000,
      Self::GenArt50000,
    ])
  }
}

#[cfg(test)]
mod tests {
  use crate::test_helpers::assert_serialization;
  use crate::common::genart_credits_pack_slug::GenArtCreditsPackSlug;

  mod explicit_checks {
    use super::*;

    #[test]
    fn test_serialization() {
      assert_serialization(GenArtCreditsPackSlug::GenArt1000, "genart_1000");
      assert_serialization(GenArtCreditsPackSlug::GenArt2500, "genart_2500");
      assert_serialization(GenArtCreditsPackSlug::GenArt5000, "genart_5000");
      assert_serialization(GenArtCreditsPackSlug::GenArt10000, "genart_10000");
      assert_serialization(GenArtCreditsPackSlug::GenArt25000, "genart_25000");
      assert_serialization(GenArtCreditsPackSlug::GenArt50000, "genart_50000");
    }

    #[test]
    fn to_str() {
      assert_eq!(GenArtCreditsPackSlug::GenArt1000.to_str(), "genart_1000");
      assert_eq!(GenArtCreditsPackSlug::GenArt2500.to_str(), "genart_2500");
      assert_eq!(GenArtCreditsPackSlug::GenArt5000.to_str(), "genart_5000");
      assert_eq!(GenArtCreditsPackSlug::GenArt10000.to_str(), "genart_10000");
      assert_eq!(GenArtCreditsPackSlug::GenArt25000.to_str(), "genart_25000");
      assert_eq!(GenArtCreditsPackSlug::GenArt50000.to_str(), "genart_50000");
    }

    #[test]
    fn from_str() {
      assert_eq!(GenArtCreditsPackSlug::from_str("genart_1000").unwrap(), GenArtCreditsPackSlug::GenArt1000);
      assert_eq!(GenArtCreditsPackSlug::from_str("genart_2500").unwrap(), GenArtCreditsPackSlug::GenArt2500);
      assert_eq!(GenArtCreditsPackSlug::from_str("genart_5000").unwrap(), GenArtCreditsPackSlug::GenArt5000);
      assert_eq!(GenArtCreditsPackSlug::from_str("genart_10000").unwrap(), GenArtCreditsPackSlug::GenArt10000);
      assert_eq!(GenArtCreditsPackSlug::from_str("genart_25000").unwrap(), GenArtCreditsPackSlug::GenArt25000);
      assert_eq!(GenArtCreditsPackSlug::from_str("genart_50000").unwrap(), GenArtCreditsPackSlug::GenArt50000);

    }

    #[test]
    fn all_variants() {
      let mut variants = GenArtCreditsPackSlug::all_variants();
      assert_eq!(variants.len(), 6);
      assert_eq!(variants.pop_first(), Some(GenArtCreditsPackSlug::GenArt1000));
      assert_eq!(variants.pop_first(), Some(GenArtCreditsPackSlug::GenArt2500));
      assert_eq!(variants.pop_first(), Some(GenArtCreditsPackSlug::GenArt5000));
      assert_eq!(variants.pop_first(), Some(GenArtCreditsPackSlug::GenArt10000));
      assert_eq!(variants.pop_first(), Some(GenArtCreditsPackSlug::GenArt25000));
      assert_eq!(variants.pop_first(), Some(GenArtCreditsPackSlug::GenArt50000));
      assert_eq!(variants.pop_first(), None);
    }
  }

  mod mechanical_checks {
    use super::*;

    #[test]
    fn variant_length() {
      use strum::IntoEnumIterator;
      assert_eq!(GenArtCreditsPackSlug::all_variants().len(), GenArtCreditsPackSlug::iter().len());
    }

    #[test]
    fn round_trip() {
      for variant in GenArtCreditsPackSlug::all_variants() {
        // Test to_str(), from_str(), Display, and Debug.
        assert_eq!(variant, GenArtCreditsPackSlug::from_str(variant.to_str()).unwrap());
        assert_eq!(variant, GenArtCreditsPackSlug::from_str(&format!("{}", variant)).unwrap());
        assert_eq!(variant, GenArtCreditsPackSlug::from_str(&format!("{:?}", variant)).unwrap());
      }
    }

    #[test]
    fn serialized_length_ok_for_database() {
      const MAX_LENGTH : usize = 16;
      for variant in GenArtCreditsPackSlug::all_variants() {
        let serialized = variant.to_str();
        assert!(serialized.len() > 0, "variant {:?} is too short", variant);
        assert!(serialized.len() <= MAX_LENGTH, "variant {:?} is too long", variant);
      }
    }
  }
}
