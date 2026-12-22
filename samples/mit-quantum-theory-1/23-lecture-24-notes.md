[← Lecture 23 Notes](22-lecture-23-notes.md) · [Contents](00-contents.md) · [Lecture 25 Notes →](24-lecture-25-notes.md)

---

# Lecture 24 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p101" href="pdf/MIT8_321F17_lec24.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 101]</sup></a> <sup>Lecture 24 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-24-dec-4-2017"></a>Lecture 24 (Dec. 4, 2017)

<a id="01-24-1-non-degenerate-time-independent-perturbation-theory"></a>

## 24.1 Non-degenerate Time-Independent Perturbation Theory

We now consider the problem of approximating the spectrum for a Hamiltonian of the form

<a id="eq-24.1"></a>

```math
H = H_{0} + V, \qquad \text{(24.1)}
```

where $`H_{0}`$ is a Hamiltonian with a known spectrum, and $`V`$ is a “small” perturbation. This is the problem we began discussing in the last lecture. As a bookkeeping device, we introduced a parameter $`\lambda`$, and wrote

<a id="eq-24.2"></a>

```math
H = H_{0} + \lambda V. \qquad \text{(24.2)}
```

This parameter will allow us to organize our power counting analysis, and we can set $`\lambda = 1`$ at the end.

We have

<a id="eq-24.3"></a>

```math
H_{0} | n_{0} \rangle = E_{n, 0} | n_{0} \rangle , \quad \langle m_{0} | n_{0} \rangle = \delta_{m_{0} ,n_{0}} , \qquad \text{(24.3)}
```

and we wish to solve

<a id="eq-24.4"></a>

```math
( H_{0} + \lambda V ) | n \rangle = E_{n} | n \rangle . \qquad \text{(24.4)}
```

We expand the energy eigenstates of $`H`$ in the form

<a id="eq-24.5"></a>

```math
| n \rangle = | n_{0} \rangle + \lambda | n_{1} \rangle + \lambda^{2} | n_{2} \rangle + \cdots , \qquad \text{(24.5)}
```

and the corresponding energy eigenvalues in the form

<a id="eq-24.6"></a>

```math
E_{n} = E_{n, 0} + \lambda E_{n, 1} + \lambda^{2} E_{n, 2} + \cdots . \qquad \text{(24.6)}
```

This gives us

<a id="eq-24.7"></a>

```math
( H_{0} + \lambda V ) ( | n_{0} \rangle + \lambda | n_{1} \rangle + \cdots ) = ( E_{n, 0} + \lambda E_{n, 1} + \cdots ) ( | n_{0} \rangle + \lambda | n_{1} \rangle + \cdots ) . \qquad \text{(24.7)}
```

**24.1.1 The First-Order Energy Shift**

We can compare the two sides of Eq. ([24.7](#eq-24.7)) order-by-order in $`\lambda`$. At <span class="fix" data-was="&#36;&#96;O \left( \lambda^{0} \right)&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} \left( \lambda^{0} \right)`$</span>, we get

<a id="eq-24.8"></a>

```math
H_{0} | n_{0} \rangle = E_{n, 0} | n_{0} \rangle , \qquad \text{(24.8)}
```

which we already knew. At <span class="fix" data-was="&#36;&#96;O \left( \lambda^{1} \right)&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} \left( \lambda^{1} \right)`$</span>, we find

<a id="eq-24.9"></a>

```math
V | n_{0} \rangle + H_{0} | n_{1} \rangle = E_{n, 0} | n_{1} \rangle + E_{n, 1} | n_{0} \rangle . \qquad \text{(24.9)}
```

If we take the inner product of this equation with $`| n_{0} \rangle`$, then we find

<a id="eq-24.10"></a>

```math
\langle n_{0} | V | n_{0} \rangle + \langle n_{0} | H_{0} | n_{1} \rangle = \langle n_{0} | E_{n, 0} | n_{1} \rangle + E_{n, 1} . \qquad \text{(24.10)}
```

The second term on the left equals the first on the right, and so we are left with

<a id="eq-24.11"></a>

```math
E_{n, 1} = \langle n_{0} | V | n_{0} \rangle . \qquad \text{(24.11)}
```

This result makes sense, even classically: if we perturb the Hamiltonian, the leading-order shift in the energy of an eigenstate is just the expectation of the perturbation in the unperturbed eigenstate.<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/MIT8_321F17_lec24.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 101]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p102" href="pdf/MIT8_321F17_lec24.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 102]</sup></a> <sup>Lecture 24 8.321 Quantum Theory I, Fall 2017</sup></span> **24.1.2 The First-Order Correction to the Eigenstate**

Next we want to find $`| n_{1} \rangle`$, the leading-order correction to the energy eigenstate. Rearranging the <span class="fix" data-was="&#36;&#96;O \left( \lambda^{1} \right)&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} \left( \lambda^{1} \right)`$</span> terms of Eq. ([24.7](#eq-24.7)), we have

<a id="eq-24.12"></a>

```math
( H_{0} - E_{n, 0} ) | n_{1} \rangle = ( E_{n, 1} - V ) | n_{0} \rangle . \qquad \text{(24.12)}
```

If we insert

<a id="eq-24.13"></a>

```math
𝟙 = \sum_{m_{0}} | m_{0} \rangle \langle m_{0} | \qquad \text{(24.13)}
```

on both sides of this equation, the left-hand side becomes

<a id="eq-24.14"></a>

```math
( H_{0} - E_{n, 0} ) | n_{1} \rangle = \sum_{m_{0}} ( H_{0} - E_{n, 0} ) | m_{0} \rangle \langle m_{0} | n_{1} \rangle = \sum_{m_{0}} ( E_{m, 0} - E_{n, 0} ) | m_{0} \rangle \langle m_{0} | n_{1} \rangle , \qquad \text{(24.14)}
```

while the right-hand side becomes

<a id="eq-24.15"></a>

```math
( E_{n, 1} - V ) | n_{0} \rangle = \sum_{m_{0}} | m_{0} \rangle \langle m_{0} | ( E_{n, 1} - V ) | n_{0} \rangle = \sum_{m_{0}} | m_{0} \rangle ( E_{n, 1} \langle m_{0} | n_{0} \rangle - \langle m_{0} | V | n_{0} \rangle ) . \qquad \text{(24.15)}
```

We now assert that we can choose $`\langle n_{0} | n_{1} \rangle = 0`$; you can check that this is possible by considering the normalization of $`| n \rangle`$. The left-hand side then becomes

<a id="eq-24.16"></a>

```math
( H_{0} - E_{n, 0} ) | n_{1} \rangle = \sum_{m_{0} \neq n_{0}} ( E_{m, 0} - E_{n, 0} ) | m_{0} \rangle \langle m_{0} | n_{1} \rangle , \qquad \text{(24.16)}
```

while the right-hand side becomes

<a id="eq-24.17"></a>

<!-- pdf2md:fix ( E_{n, 1} - V ) | n_{0} \rangle = \sum_{m_{0}} | m_{0} \rangle ( \langle n_{0} | V | n_{0} \rangle \delta_{n_{0} m_{0}} - \langle m_{0} | V | n_{0} \rangle ) = - \sum_{m_{0} \neq n_{0}} | m_{0} \rangle \langle m_{0} | V | n_{0} \rangle . \qquad \text{(24.17)} -->

```math
( E_{n, 1} - V ) | n_{0} \rangle = \sum_{m_{0}} | m_{0} \rangle ( \langle n_{0} | V | n_{0} \rangle \delta_{n_{0} m_{0}} - \langle m_{0} | V | n_{0} \rangle ) = - \sum_{m_{0} \neq n_{0}} | m_{0} \rangle \langle m_{0} | V | n_{0} \rangle . \qquad \text{(24.17)}
```

Comparing these expressions, we find

<a id="eq-24.18"></a>

```math
| n_{1} \rangle = \sum_{m_{0} \neq n_{0}} \frac{| m_{0} \rangle \langle m_{0} | V | n_{0} \rangle}{E_{n, 0} - E_{m, 0}} . \qquad \text{(24.18)}
```

Note that this expression only makes sense when the energy eigenvalues of $`H_{0}`$ are not degenerate.

We can now deduce a condition for the validity of perturbation theory: we demand that $`\langle n_{1} | n_{1} \rangle`$ 1 so that the first correction to the energy eigenstates is small, i.e., that

<a id="eq-24.19"></a>

<!-- pdf2md:fix | \langle m_{0} | V | n_{0} \rangle | | E_{n, 0} - E_{m, 0} | \qquad \text{(24.19)} -->

```math
| \langle m_{0} | V | n_{0} \rangle | \ll | E_{n, 0} - E_{m, 0} | \qquad \text{(24.19)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The sign ≪ between the two sides was missing.

and that their ratio decreases rapidly enough with increasing $`m_{0}`$.

**24.1.3 The Second-Order Energy Shift**

Now, we are prepared to compute $`E_{n, 2}`$, the second-order correction to the energy. At <span class="fix" data-was="&#36;&#96;O \left( \lambda^{2} \right)&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} \left( \lambda^{2} \right)`$</span> in Eq. ([24.7](#eq-24.7)), we have

<a id="eq-24.20"></a>

```math
H_{0} | n_{2} \rangle + V | n_{1} \rangle = E_{n, 0} | n_{2} \rangle + E_{n, 1} | n_{1} \rangle + E_{n, 2} | n_{0} \rangle . \qquad \text{(24.20)}
```

If we take the inner product with $`| n_{0} \rangle`$, we can use

<a id="eq-24.21"></a>

```math
\langle n_{0} | H_{0} | n_{2} \rangle = E_{n, 0} \langle n_{0} | n_{2} \rangle , \qquad \text{(24.21)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec24.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 102]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p103" href="pdf/MIT8_321F17_lec24.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 103]</sup></a> <sup>Lecture 24 8.321 Quantum Theory I, Fall 2017</sup>

to eliminate the first term from each side, leaving us with

<a id="eq-24.22"></a>

<!-- pdf2md:fix \langle n_{0} | V | n_{1} \rangle = E_{n, 1} \langle n_{0} | n_{1} \rangle 0 + E_{n, 2} \langle n_{0} | n_{0} \rangle . \qquad \text{(24.22)} -->

```math
\langle n_{0} | V | n_{1} \rangle = E_{n, 1} \cancel{\langle n_{0} | n_{1} \rangle}^{\, 0} + E_{n, 2} \langle n_{0} | n_{0} \rangle . \qquad \text{(24.22)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The page strikes ⟨n₀|n₁⟩ through with an arrow that ends at a 0 (the term vanishes); it had come out as “: ⟩ 0”.

Because $`| n_{0} \rangle`$ is normalized, this gives us

<a id="eq-24.23"></a>

```math
E_{n, 2} = \langle n_{0} | V | n_{1} \rangle = \sum_{m_{0} \neq n_{0}} \frac{| \langle n_{0} | V | m_{0} \rangle |^{2}}{E_{n, 0} - E_{m, 0}} . \qquad \text{(24.23)}
```

Again, this only makes sense if the energy eigenstates of $`H_{0}`$ are non-degenerate. To second order, we then have

<a id="eq-24.24"></a>

<!-- pdf2md:fix E_{n} = E_{n, 0} + \langle n_{0} | V | n_{0} \rangle + \sum_{m_{0} \neq n_{0}} \frac{| \langle n_{0} | V | m_{0} \rangle |^{2}}{E_{n, 0} - E_{m, 0}} + O \left( V^{3} \right) . \qquad \text{(24.24)} -->

```math
E_{n} = E_{n, 0} + \langle n_{0} | V | n_{0} \rangle + \sum_{m_{0} \neq n_{0}} \frac{| \langle n_{0} | V | m_{0} \rangle |^{2}}{E_{n, 0} - E_{m, 0}} + \mathcal{O} \left( V^{3} \right) . \qquad \text{(24.24)}
```
<!-- mdBun:improved by="Claude" -->

<a id="02-24-2-examples-of-time-independent-perturbation-theory"></a>

## 24.2 Examples of Time-Independent Perturbation Theory

**24.2.1 Spin in a Magnetic Field**

Consider a spin-$`\frac{1}{2}`$ in a magnetic field of the form

<a id="eq-24.25"></a>

```math
\boldsymbol{B} = B_{x} \hat{\boldsymbol{x}} + B_{0} \hat{\boldsymbol{z}} , \qquad \text{(24.25)}
```

with $`B_{x} \quad B_{0}`$ (assume that both $`B_{x}`$ and $`B_{0}`$ are positive). The Hamiltonian is

<a id="eq-24.26"></a>

```math
H = - \gamma \boldsymbol{B} \cdot \boldsymbol{S} = - \gamma ( B_{0} S^{z} + B_{x} S^{z} ) = - \gamma \frac{\hbar}{2} ( B_{0} \sigma^{z} + B_{x} \sigma^{x} ) . \qquad \text{(24.26)}
```

To analyze this system using perturbation theory, we define

<a id="eq-24.27"></a>

```math
H_{0} = - \frac{\gamma \hbar}{2} B_{0} \sigma^{z} , \quad V = - \frac{\gamma \hbar}{2} B_{x} \sigma^{x} . \qquad \text{(24.27)}
```

To zeroth order, the energy eigenstates are $`| + \rangle`$ with energy $`- \gamma \hbar B_{0} / 2`$ and $`| - \rangle`$ with energy +$`\gamma \hbar B_{0} / 2 .`$ To second order, the shift in the energy of the state $`| + \rangle`$ is

<a id="eq-24.28"></a>

<!-- pdf2md:fix \begin{aligned} \Delta E_{+} &= \langle + | V | + \rangle + \frac{| \langle - | | \rangle | V + {}^{2}}{E_{+} - E_{-}} \\ &= - \frac{\gamma \hbar B_{x}}{2} \langle + | \sigma^{x} | + \rangle 0 + \left( \frac{\gamma \hbar B_{x}}{2} \right)^{2} \frac{| \langle - | \sigma^{x} | + \rangle |^{2}}{- \gamma \hbar B_{0}} \\ &= \frac{\gamma \hbar}{2} \left( - \frac{B_{x}^{2}}{2 B_{0}} \right) . \end{aligned} \qquad \text{(24.28)} -->

```math
\begin{aligned} \Delta E_{+} &= \langle + | V | + \rangle + \frac{| \langle - | V | + \rangle |^{2}}{E_{+} - E_{-}} \\ &= - \frac{\gamma \hbar B_{x}}{2} \cancel{\langle + | \sigma^{x} | + \rangle}^{\, 0} + \left( \frac{\gamma \hbar B_{x}}{2} \right)^{2} \frac{| \langle - | \sigma^{x} | + \rangle |^{2}}{- \gamma \hbar B_{0}} \\ &= \frac{\gamma \hbar}{2} \left( - \frac{B_{x}^{2}}{2 B_{0}} \right) . \end{aligned} \qquad \text{(24.28)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The numerator of the first row had come apart; in the second row the page strikes ⟨+|σˣ|+⟩ through with an arrow that ends at a 0.

Similarly, we find

<a id="eq-24.29"></a>

```math
\Delta E_{-} = \frac{\gamma \hbar}{2} \left( \frac{B_{x}^{2}}{2 B_{0}} \right) . \qquad \text{(24.29)}
```

Thus, the higher energy eigenvalue increases and the lower energy eigenvalue decreases. This is a general property of non-degenerate, time-independent perturbation theory: the second-order perturbation will always lower the energy of the ground state, because the numerator will be positive (as it is the sum of squares) and the denominator will be negative (as the ground state has lower energy than each other state).

We know the exact energy eigenvalues for this system are

<a id="eq-24.30"></a>

<!-- pdf2md:fix \mp \frac{\gamma \hbar}{2} \sqrt{B_{0}^{2} + B_{x}^{2}} \approx \mp \frac{\gamma \hbar}{2} B_{0} \left( 1 + \frac{B_{x}^{2}}{2 B_{0}^{2}} + \cdots \right) = \mp \frac{\gamma \hbar}{2} B_{0} + \frac{\gamma \hbar}{2} \left( \mp \frac{B_{x}^{2}}{2 B_{0}} \right) + O \left( B_{x}^{3} \right) , \qquad \text{(24.30)} -->

```math
\mp \frac{\gamma \hbar}{2} \sqrt{B_{0}^{2} + B_{x}^{2}} \approx \mp \frac{\gamma \hbar}{2} B_{0} \left( 1 + \frac{B_{x}^{2}}{2 B_{0}^{2}} + \cdots \right) = \mp \frac{\gamma \hbar}{2} B_{0} + \frac{\gamma \hbar}{2} \left( \mp \frac{B_{x}^{2}}{2 B_{0}} \right) + \mathcal{O} \left( B_{x}^{3} \right) , \qquad \text{(24.30)}
```
<!-- mdBun:improved by="Claude" -->

which exactly matches our calculation from perturbation theory.

<div align="right"><a href="pdf/MIT8_321F17_lec24.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 103]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p104" href="pdf/MIT8_321F17_lec24.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 104]</sup></a> <sup>Lecture 24 8.321 Quantum Theory I, Fall 2017</sup>

**24.2.2 The Quadratic Stark effect**

Consider an atom in a weak uniform external electric field. What is the effect on the ground state energy? We will not worry about the issue of ionization, as the likelihood of ionization from applying a small electric field is very small. Thus, we ignore the possibility that the electron can escape from the atom.

We take the unperturbed Hamiltonian to be

<a id="eq-24.31"></a>

```math
H_{0} = \frac{p^{2}}{2 m} + V_{0} ( r ) , \qquad \text{(24.31)}
```

With $`V_{0}`$ rotationally symmetric, e.g.

<a id="eq-24.32"></a>

```math
V_{0} = - \frac{e^{2}}{r} \qquad \text{(24.32)}
```

for the hydrogen atom. We then take the perturbing Hamiltonian to be

<a id="eq-24.33"></a>

```math
V = - eEz, \qquad \text{(24.33)}
```

where we have simply defined the $`z`$-axis to be the one pointing in the direction of the electric field. The energy shift of the ground state is then

<a id="eq-24.34"></a>

```math
\Delta E_{0} = \langle 0 | V | 0 \rangle + \sum_{n \neq 0} \frac{| \langle n | V | 0 \rangle |^{2}}{E_{0} - E_{n}} + \cdots . \qquad \text{(24.34)}
```

The first term vanishes by symmetry arguments, using either parity or rotational symmetry. Thus, the shift starts at second order. We then have

<a id="eq-24.35"></a>

```math
\Delta E_{0} = e^{2} E^{2} \sum_{n \neq 0} \frac{| \langle n | z | 0 \rangle |^{2}}{E_{0} - E_{n}} + \cdots . \qquad \text{(24.35)}
```

The second-order term is negative. We define $`\alpha`$, called the _atomic polarizability_, such that

<a id="eq-24.36"></a>

```math
\Delta E_{0} = - \frac{1}{2} \alpha E^{2} + \cdots . \qquad \text{(24.36)}
```

We could have written this form down simply by symmetry arguments, but now we have a way to calculate its value:

<a id="eq-24.37"></a>

```math
\alpha = 2 e^{2} \sum_{n \neq 0} \frac{| \langle n | z | 0 \rangle |^{2}}{E_{n} - E_{0}} . \qquad \text{(24.37)}
```

In order to proceed further, we need to know the particular value of $`V_{0} ( r )`$ for the system we are trying to solve. For the hydrogen atom, it turns out that this calculation can be done exactly. Dimensional analysis gives us most of the answer: we have

<a id="eq-24.38"></a>

```math
\alpha \sim e^{2} \frac{\text{ length }^{2}}{\text{ energy }} . \qquad \text{(24.38)}
```

The only length scale in the hydrogen atom is the Bohr radius $`a_{0}`$, and the only energy scale is $`e^{2} /a_{0}`$, which is a Rydberg. Thus, we have

<a id="eq-24.39"></a>

```math
\alpha \sim \frac{e^{2} a_{0}^{2}}{e^{2} /a_{0}} \sim a_{0}^{3} . \qquad \text{(24.39)}
```

For hydrogen, the exact answer turns out to be

<a id="eq-24.40"></a>

```math
\alpha = 4 . 5 a_{0}^{3} . \qquad \text{(24.40)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec24.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 104]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p105" href="pdf/MIT8_321F17_lec24.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 105]</sup></a> <sup>Lecture 24 8.321 Quantum Theory I, Fall 2017</sup>

**24.2.3 Van der Waals Interaction**

An important interaction in chemistry and biology is the van der Waals force. Given two (hydrogen) atoms in their respective ground states, separated by a distance $`r \quad a_{0}`$ (with $`a_{0}`$ the Bohr radius), how does the total ground state energy depend on $`r`$?

Take the direction of separation to be the $`z`$-direction. We will take the two protons to be fixed in position. The full Hamiltonian is

<a id="eq-24.41"></a>

```math
\begin{aligned} H &= H_{0} + H_{1} , \\ H_{0} &= - \frac{\hbar^{2}}{2 m} \left( \nabla_{1}^{2} + \nabla_{2}^{2} \right) - \frac{e^{2}}{r_{1}} - \frac{e^{2}}{r_{2}} , \\ H_{1} &= \frac{e^{2}}{r} + \frac{e^{2}}{| \boldsymbol{r} + \boldsymbol{r}_{2} - \boldsymbol{r}_{1} |} - \frac{e^{2}}{| \boldsymbol{r} + \boldsymbol{r}_{2} |} - \frac{e^{2}}{| \boldsymbol{r} - \boldsymbol{r}_{1} |} , \end{aligned} \qquad \text{(24.41)}
```

where $`\boldsymbol{r}`$ is the vector separating the protons, and $`\boldsymbol{r}_{i}`$ are the vectors separating the electrons from their respective protons.

If $`r \quad a_{0}`$, then we can expand $`H_{1}`$ in powers of $`\boldsymbol{r}_{i} /r`$. This is a multipole expansion. The leading term in this case is a dipole–dipole interaction,

<a id="eq-24.42"></a>

<!-- pdf2md:fix \begin{aligned} H_{1} &= \frac{e^{2}}{r^{3}} ( x_{1} x_{2} + y_{1} y_{2} - 2 z_{1} z_{2} ) + O \left( \frac{1}{r^{4}} \right) \\ &= \frac{e^{2}}{r^{3}} ( \boldsymbol{r}_{1} \cdot \boldsymbol{r}_{2} - 3 ( \boldsymbol{r}_{1} \cdot \hat{\boldsymbol{r}} ) ( \boldsymbol{r}_{2} \cdot \hat{\boldsymbol{r}} ) ) + O \left( \frac{1}{r^{4}} \right) . \end{aligned} \qquad \text{(24.42)} -->

```math
\begin{aligned} H_{1} &= \frac{e^{2}}{r^{3}} ( x_{1} x_{2} + y_{1} y_{2} - 2 z_{1} z_{2} ) + \mathcal{O} \left( \frac{1}{r^{4}} \right) \\ &= \frac{e^{2}}{r^{3}} ( \boldsymbol{r}_{1} \cdot \boldsymbol{r}_{2} - 3 ( \boldsymbol{r}_{1} \cdot \hat{\boldsymbol{r}} ) ( \boldsymbol{r}_{2} \cdot \hat{\boldsymbol{r}} ) ) + \mathcal{O} \left( \frac{1}{r^{4}} \right) . \end{aligned} \qquad \text{(24.42)}
```
<!-- mdBun:improved by="Claude" -->

We then perturb in $`H_{1}`$. The zeroth order ground state is

<a id="eq-24.43"></a>

```math
\psi_{\text{ gd }} = \psi_{\text{ gd }}^{1} ( \boldsymbol{r}_{1} ) \psi_{\text{ gd }}^{2} ( \boldsymbol{r}_{2} ) . \qquad \text{(24.43)}
```

We then have

<a id="eq-24.44"></a>

```math
\begin{aligned} \Delta E^{( 1 )} &= \langle \text{ gd } | H_{1} ( \boldsymbol{r}_{1} , \boldsymbol{r}_{2} ) | \text{ gd } \rangle \\ &= e^{2} \langle \text{ gd } | \frac{x_{1} x_{2} + y_{1} y_{2} - 2 z_{1} z_{2}}{r^{3}} | \text{ gd } \rangle . \end{aligned} \qquad \text{(24.44)}
```

Note that

<a id="eq-24.45"></a>

```math
\langle \text{ gd } | x_{1} x_{2} | \text{ gd } \rangle = \langle ( \text{ gd } )_{1} | x_{1} | ( \text{ gd } )_{1} \rangle \langle ( \text{ gd } )_{2} | x_{2} | ( \text{ gd } )_{2} \rangle = 0 , \qquad \text{(24.45)}
```

and similarly for all terms in $`\Delta E^{( 1 )}`$. Thus, the leading-order energy shift comes in at second order. We find

<a id="eq-24.46"></a>

```math
\Delta E^{( 2 )} = \frac{e^{4}}{r^{6}} \sum_{k \neq 0} \frac{| \langle k_{1} ,k_{2} | x_{1} x_{2} + y_{1} y_{2} - 2 z_{1} z_{2} | 0 , 0 \rangle |^{2}}{E_{0 , 0} - E_{k_{1} ,k_{2}}} . \qquad \text{(24.46)}
```

Dimensional analysis tells us that

<a id="eq-24.47"></a>

```math
\Delta E^{( 2 )} \sim - \frac{e^{4}}{r^{6}} \frac{a_{0}^{4}}{\text{ Ry }} \sim - \frac{e^{2} a_{0}^{5}}{r^{6}} , \qquad \text{(24.47)}
```

where the Rydberg is $`e^{2} /a_{0}`$. The punchline is that there is a weak attractive interaction, which is the van der Waals interaction. This is a purely quantum mechanical effect, arising because the dipole–dipole interaction induces virtual transitions to the excited states in each atom.


---

[← Lecture 23 Notes](22-lecture-23-notes.md) · [Contents](00-contents.md) · [Lecture 25 Notes →](24-lecture-25-notes.md)
