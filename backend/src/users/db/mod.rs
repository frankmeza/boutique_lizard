use chrono::Utc;
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::DbConn;
use crate::schema::users;
use crate::users::models::{NewUser, UpdateUser, User};

pub fn create_user(conn: &mut DbConn, new_user: NewUser) -> QueryResult<User> {
    diesel::insert_into(users::table)
        .values(&new_user)
        .returning(User::as_returning())
        .get_result(conn)
}

pub fn get_user_by_id(conn: &mut DbConn, user_id: Uuid) -> QueryResult<User> {
    users::table.find(user_id).first(conn)
}

pub fn get_user_by_email(conn: &mut DbConn, user_email: &str) -> QueryResult<User> {
    users::table
        .filter(users::email.eq(user_email))
        .first(conn)
}

pub fn get_all_users(conn: &mut DbConn) -> QueryResult<Vec<User>> {
    users::table.order(users::created_at.desc()).load(conn)
}

pub fn update_user(conn: &mut DbConn, user_id: Uuid, updates: UpdateUser) -> QueryResult<User> {
    let updates = UpdateUser {
        updated_at: Some(Utc::now().naive_utc()),
        ..updates
    };

    diesel::update(users::table.find(user_id))
        .set(&updates)
        .returning(User::as_returning())
        .get_result(conn)
}

pub fn delete_user(conn: &mut DbConn, user_id: Uuid) -> QueryResult<usize> {
    diesel::delete(users::table.find(user_id)).execute(conn)
}
