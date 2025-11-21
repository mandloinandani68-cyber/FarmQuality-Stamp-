#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, contracterror, Env, Address, String, symbol_short, Symbol};

#[contracttype]
#[derive(Clone)]
pub struct Farm {
    pub farm_id: String,
    pub owner: Address,
    pub name: String,
    pub location: String,
    pub certified: bool,
    pub registration_date: u64,
}

#[contracttype]
#[derive(Clone)]
pub struct Product {
    pub product_id: u64,
    pub farm_id: String,
    pub name: String,
    pub batch_number: String,
    pub harvest_date: u64,
    pub quality_grade: u32, // 1-5 stars
    pub verified: bool,
    pub verification_date: u64,
}

#[contracttype]
#[derive(Clone)]
pub struct QualityInspection {
    pub inspection_id: u64,
    pub product_id: u64,
    pub inspector: Address,
    pub grade: u32,
    pub notes: String,
    pub inspection_date: u64,
    pub passed: bool,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum FarmError {
    FarmExists = 1,
    FarmNotFound = 2,
    ProductNotFound = 3,
    InspectionNotFound = 4,
    Unauthorized = 5,
    InvalidGrade = 6,
    AlreadyVerified = 7,
    NotCertified = 8,
}

const FARM_KEY: Symbol = symbol_short!("farm");
const PRODUCT_KEY: Symbol = symbol_short!("product");
const INSPECT_KEY: Symbol = symbol_short!("inspect");

#[contract]
pub struct FarmQualityStamp;

#[contractimpl]
impl FarmQualityStamp {
    // Register a new farm
    pub fn register_farm(
        env: Env,
        farm_id: String,
        owner: Address,
        name: String,
        location: String,
    ) -> Result<(), FarmError> {
        owner.require_auth();

        if env.storage().instance().has(&(FARM_KEY, farm_id.clone())) {
            return Err(FarmError::FarmExists);
        }

        let farm = Farm {
            farm_id: farm_id.clone(),
            owner,
            name,
            location,
            certified: false,
            registration_date: env.ledger().timestamp(),
        };

        env.storage().instance().set(&(FARM_KEY, farm_id), &farm);

        Ok(())
    }

    // Certify a farm
    pub fn certify_farm(
        env: Env,
        farm_id: String,
    ) -> Result<(), FarmError> {
        let mut farm: Farm = env.storage().instance()
            .get(&(FARM_KEY, farm_id.clone()))
            .ok_or(FarmError::FarmNotFound)?;

        if farm.certified {
            return Err(FarmError::AlreadyVerified);
        }

        farm.certified = true;

        env.storage().instance().set(&(FARM_KEY, farm_id), &farm);

        Ok(())
    }

    // Register a product from farm
    pub fn register_product(
        env: Env,
        product_id: u64,
        farm_id: String,
        name: String,
        batch_number: String,
        harvest_date: u64,
    ) -> Result<(), FarmError> {
        let farm: Farm = env.storage().instance()
            .get(&(FARM_KEY, farm_id.clone()))
            .ok_or(FarmError::FarmNotFound)?;

        farm.owner.require_auth();

        if !farm.certified {
            return Err(FarmError::NotCertified);
        }

        let product = Product {
            product_id,
            farm_id,
            name,
            batch_number,
            harvest_date,
            quality_grade: 0,
            verified: false,
            verification_date: 0,
        };

        env.storage().instance().set(&(PRODUCT_KEY, product_id), &product);

        Ok(())
    }

    // Conduct quality inspection
    pub fn conduct_inspection(
        env: Env,
        inspection_id: u64,
        product_id: u64,
        inspector: Address,
        grade: u32,
        notes: String,
        passed: bool,
    ) -> Result<(), FarmError> {
        inspector.require_auth();

        if grade < 1 || grade > 5 {
            return Err(FarmError::InvalidGrade);
        }

        let mut product: Product = env.storage().instance()
            .get(&(PRODUCT_KEY, product_id))
            .ok_or(FarmError::ProductNotFound)?;

        let inspection = QualityInspection {
            inspection_id,
            product_id,
            inspector,
            grade,
            notes,
            inspection_date: env.ledger().timestamp(),
            passed,
        };

        // Update product with inspection results
        if passed {
            product.quality_grade = grade;
            product.verified = true;
            product.verification_date = env.ledger().timestamp();
        }

        env.storage().instance().set(&(PRODUCT_KEY, product_id), &product);
        env.storage().instance().set(&(INSPECT_KEY, inspection_id), &inspection);

        Ok(())
    }

    // Get farm details
    pub fn get_farm(
        env: Env,
        farm_id: String,
    ) -> Result<Farm, FarmError> {
        env.storage().instance()
            .get(&(FARM_KEY, farm_id))
            .ok_or(FarmError::FarmNotFound)
    }

    // Get product details
    pub fn get_product(
        env: Env,
        product_id: u64,
    ) -> Result<Product, FarmError> {
        env.storage().instance()
            .get(&(PRODUCT_KEY, product_id))
            .ok_or(FarmError::ProductNotFound)
    }

    // Get inspection details
    pub fn get_inspection(
        env: Env,
        inspection_id: u64,
    ) -> Result<QualityInspection, FarmError> {
        env.storage().instance()
            .get(&(INSPECT_KEY, inspection_id))
            .ok_or(FarmError::InspectionNotFound)
    }

    // Update farm location
    pub fn update_farm_location(
        env: Env,
        farm_id: String,
        new_location: String,
    ) -> Result<(), FarmError> {
        let mut farm: Farm = env.storage().instance()
            .get(&(FARM_KEY, farm_id.clone()))
            .ok_or(FarmError::FarmNotFound)?;

        farm.owner.require_auth();

        farm.location = new_location;

        env.storage().instance().set(&(FARM_KEY, farm_id), &farm);

        Ok(())
    }
}
