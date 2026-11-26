use crate::features::clientes::cliente_repositorio;
use crate::features::clientes::models::cliente::Cliente;
use crate::infrastructure::database::establish_connection;

pub fn listar() -> Vec<Cliente> {
    let conn = establish_connection();
    cliente_repositorio::listar(&conn).unwrap()
}

pub fn criar(nome: String, telefone: String) -> bool {
    let Ok(cliente) = Cliente::novo(nome, telefone) else {
        return false;
    };
    let conn = establish_connection();
    cliente_repositorio::criar(&conn, cliente.nome(), cliente.telefone()).is_ok()
}

pub fn alterar(id: u32, nome: String, telefone: String) -> bool {
    let Ok(cliente) = Cliente::novo(nome, telefone) else {
        return false;
    };
    let conn = establish_connection();
    cliente_repositorio::atualizar(&conn, id, cliente.nome(), cliente.telefone()).is_ok()
}

pub fn excluir_por_id(id: u32) -> bool {
    let conn = establish_connection();
    cliente_repositorio::excluir(&conn, id).is_ok()
}

pub fn buscar_por_id(id: u32) -> Cliente {
    let conn = establish_connection();
    cliente_repositorio::buscar_por_id(&conn, id).unwrap_or_else(|_| {
        Cliente::com_id(id, "Cliente não encontrado".to_string(), String::new())
            .expect("o cliente de fallback deve ser válido")
    })
}
