div.innerHTML += `
  <div class="card">
    <img src="${m.imagem}" width="100%">
    <h3>${m.nome}</h3>
    <p>R$ ${m.preco}</p>
    <a href="${m.link}" target="_blank">
      <button>Ver anúncio</button>
    </a>
  </div>
`;