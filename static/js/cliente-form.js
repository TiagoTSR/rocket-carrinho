document.querySelectorAll("[data-cliente-form]").forEach((form) => {
  const campoTelefone = form.querySelector("[data-telefone-formatado]");
  const telefoneDigitos = form.querySelector("[data-telefone-digitos]");

  const formatarTelefone = (valor) => {
    const digitos = valor.replace(/\D/g, "").slice(0, 11);
    if (digitos.length === 0) return "";
    if (digitos.length <= 2) return `(${digitos}`;

    const ddd = digitos.slice(0, 2);
    const numero = digitos.slice(2);
    if (numero.length <= 4) return `(${ddd}) ${numero}`;

    const tamanhoPrefixo = numero.length > 8 ? 5 : 4;
    return `(${ddd}) ${numero.slice(0, tamanhoPrefixo)}-${numero.slice(tamanhoPrefixo)}`;
  };

  campoTelefone.value = formatarTelefone(campoTelefone.value);
  campoTelefone.addEventListener("input", () => {
    campoTelefone.value = formatarTelefone(campoTelefone.value);
  });

  form.addEventListener("submit", () => {
    telefoneDigitos.value = campoTelefone.value.replace(/\D/g, "");
  });
});
