const API = "http://127.0.0.1:3000";

// ================= LOGIN =================

async function login(){

    const cpf =
        document.getElementById("cpf").value;

    const senha =
        document.getElementById("senha").value;

    const res = await fetch(

        API + "/login",

        {

            method:"POST",

            headers:{

                "Content-Type":"application/json"
            },

            body: JSON.stringify({

                cpf,
                senha
            })
        }
    );

    const data =
        await res.json();

    if(data.status === "ok"){

        localStorage.setItem(

            "usuario_id",
            data.id
        );

        localStorage.setItem(

            "usuario_nome",
            data.nome
        );

        document
            .getElementById("loginBox")
            .classList
            .add("hidden");

        document
            .getElementById("app")
            .classList
            .remove("hidden");

        document
            .getElementById("usuarioNome")
            .innerText = data.nome;

    } else {

        alert("CPF ou senha inválidos");
    }
}

// ================= CADASTRO =================

async function cadastrar(){

    const nome =
        document.getElementById("nome").value;

    const cpf =
        document.getElementById("cpf_cad").value;

    const senha =
        document.getElementById("senha_cad").value;

    const tipo =
        document.getElementById("adminCheck").checked

        ? "admin"

        : "usuario";

    const res = await fetch(

        API + "/cadastro",

        {

            method:"POST",

            headers:{

                "Content-Type":"application/json"
            },

            body: JSON.stringify({

                nome,
                cpf,
                senha,
                tipo
            })
        }
    );

    const data =
        await res.json();

    alert(data.msg);

    mostrarLogin();
}

// ================= TELAS =================

function mostrarCadastro(){

    document
        .getElementById("loginBox")
        .classList
        .add("hidden");

    document
        .getElementById("cadastroBox")
        .classList
        .remove("hidden");
}

function mostrarLogin(){

    document
        .getElementById("cadastroBox")
        .classList
        .add("hidden");

    document
        .getElementById("loginBox")
        .classList
        .remove("hidden");
}

// ================= LOGOUT =================

function logout(){

    localStorage.clear();

    location.reload();
}

// ================= BUSCAR MOTOS =================

async function buscar(){

    const pesquisa =
        document
            .getElementById("pesquisa")
            .value
            .toLowerCase();

    const resultado =
        document.getElementById("resultado");

    resultado.innerHTML = "";

    const res =
        await fetch(API + "/motos");

    const motos =
        await res.json();

    const filtradas = motos.filter(m =>

        m.nome
        .toLowerCase()
        .includes(pesquisa)
    );

    filtradas.forEach(m => {

        resultado.innerHTML += `

        <div class="card">

            <img src="${m.imagem}">

            <div class="card-content">

                <h2>${m.nome}</h2>

                <p>${m.ano}</p>

                <p>${m.km} KM</p>

                <div class="preco">

                    R$ ${m.preco}

                </div>

                <button
                    onclick="selecionarMoto(
                        ${m.id},
                        ${m.preco}
                    )"
                >

                    Selecionar

                </button>

            </div>

        </div>
        `;
    });
}

// ================= SELECIONAR MOTO =================

async function selecionarMoto(

    motoId,
    preco

){

    document
        .getElementById("valor")
        .value = preco;

    localStorage.setItem(

        "ultimaMoto",
        motoId
    );

    const usuario_id =
        localStorage.getItem("usuario_id");

    await fetch(

        API + "/salvar_busca",

        {

            method:"POST",

            headers:{

                "Content-Type":"application/json"
            },

            body: JSON.stringify({

                usuario_id:
                    parseInt(usuario_id),

                moto_id:
                    motoId
            })
        }
    );
}

// ================= CALCULADORA =================

function calcular(){

    const valor =
        parseFloat(
            document
            .getElementById("valor")
            .value
        );

    const entrada =
        parseFloat(
            document
            .getElementById("entrada")
            .value
        );

    const juros =
        parseFloat(
            document
            .getElementById("juros")
            .value
        );

    const parcelas =
        parseInt(
            document
            .getElementById("parcelas")
            .value
        );

    const financiado =
        valor - entrada;

    const taxa =
        juros / 100;

    const total =
        financiado *
        Math.pow(

            1 + taxa,
            parcelas
        );

    const parcela =
        total / parcelas;

    const jurosPago =
        total - financiado;

    document
        .getElementById("resultadoCalc")
        .innerHTML = `

        <div class="calc-result">

            <p>

                Valor financiado:
                <strong>
                    R$ ${financiado.toFixed(2)}
                </strong>

            </p>

            <p>

                Parcela:
                <strong>
                    R$ ${parcela.toFixed(2)}
                </strong>

            </p>

            <p>

                Total com juros:
                <strong>
                    R$ ${total.toFixed(2)}
                </strong>

            </p>

            <p>

                Juros pagos:
                <strong>
                    R$ ${jurosPago.toFixed(2)}
                </strong>

            </p>

        </div>
        `;
}

// ================= HISTORICO =================

async function carregarHistorico(){

    const historicoDiv =
        document.getElementById("historico");

    if(!historicoDiv) return;

    const res =
        await fetch(API + "/historico");

    const lista =
        await res.json();

    historicoDiv.innerHTML = "";

    const total =
        document.getElementById("totalHistorico");

    if(total){

        total.innerText =
            lista.length + " pesquisas";
    }

    if(lista.length === 0){

        historicoDiv.innerHTML = `

        <div class="nenhuma-busca">

            Nenhuma pesquisa encontrada

        </div>
        `;

        return;
    }

    lista.forEach(h => {

        historicoDiv.innerHTML += `

        <div class="card hist-card">

            <button
                class="delete-hist"
                onclick="deletarHistorico(${h.id})"
            >

                ✕

            </button>

            <img src="${h.imagem}">

            <div class="card-content">

                <h2>${h.nome}</h2>

                <div class="preco">

                    R$ ${h.preco}

                </div>

                <small class="data-hist">

                    ${h.criado_em}

                </small>

            </div>

        </div>
        `;
    });
}

// ================= DELETE HIST =================

async function deletarHistorico(id){

    const confirmar =
        confirm("Deseja remover do histórico?");

    if(!confirmar) return;

    await fetch(

        API + "/deletar_historico/" + id,

        {
            method:"DELETE"
        }
    );

    carregarHistorico();
}

console.log("SCRIPT OK");