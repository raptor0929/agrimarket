//! Program error codes.

use anchor_lang::prelude::*;

#[error_code]
pub enum AgrimarketError {
    #[msg("Invalid fee percentage")]
    InvalidFee,
    #[msg("Invalid order status for this action")]
    InvalidOrderStatus,
    #[msg("Invalid trip status for this action")]
    InvalidTripStatus,
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Acknowledged amount exceeds funded amount")]
    ExceedsFundedAmount,
    #[msg("Buyer has already approved; seller cannot update")]
    BuyerAlreadyApproved,
    #[msg("Seller has not acknowledged trip")]
    SellerNotAcknowledged,
    #[msg("Buyer has not requested finish order")]
    BuyerHasNotRequestedFinish,
    #[msg("Invalid trip index")]
    InvalidTripIndex,
    #[msg("Arithmetic overflow")]
    Overflow,
}
