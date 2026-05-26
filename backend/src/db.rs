use mysql::{
    Pool,
    PooledConn
};

pub fn get_conn()
-> Result<PooledConn, mysql::Error> {

    let url =

        "mysql://root:Davi2005@localhost/moto_app";

    let pool =
        Pool::new(url)?;

    pool.get_conn()
}