/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/login.rs`,
// commit 3adead9) ; identifiants contrôlés par `sasl::Credentials` ; jetons effacés après
// lecture.

//! `LOGIN userid password`.

use zeroize::Zeroizing;

use super::{end, Result};
use crate::imap::error::syntax;
use crate::imap::receiver::Token;
use crate::imap::response::login::Arguments;
use crate::sasl::Credentials;

/// Lit `LOGIN`.
pub fn parse(tokens: Vec<Token>) -> Result<Arguments> {
    let mut tokens = tokens.into_iter();
    let username = tokens.next().and_then(Token::into_argument);
    let password = tokens.next().and_then(Token::into_argument);
    end(tokens)?;
    let (Some(username), Some(password)) = (username, password) else {
        return Err(syntax("Missing arguments."));
    };
    let password = Zeroizing::new(password);
    Credentials::new(&username, password)
        .map(|credentials| Arguments { credentials })
        .map_err(|_| syntax("Invalid user name or password syntax."))
}
