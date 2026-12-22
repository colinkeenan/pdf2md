[← Lecture 24 Notes](23-lecture-24-notes.md) · [Contents](00-contents.md) · [Lecture 26 Notes →](25-lecture-26-notes.md)

---

# Lecture 25 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p106" href="pdf/MIT8_321F17_lec25.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 106]</sup></a> <sup>Lecture 25 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-25-dec-6-2017"></a>Lecture 25 (Dec. 6, 2017)

<a id="01-25-1-degenerate-perturbation-theory"></a>

## 25.1 Degenerate Perturbation Theory

Previously, when discussing perturbation theory, we restricted ourselves to the case where the unperturbed energy levels were not degenerate. We will now consider the case where the unperturbed Hamiltonian has degeneracies. Suppose the eigenstate $`| n_{0} \rangle`$ is degenerate with $`| k_{0} \rangle`$, i.e., $`E_{n, 0} = E_{k, 0}`$. We clearly cannot use the formula from last class for the first-order correction to the eigenstate,

<a id="eq-25.1"></a>

```math
| n \rangle = | n_{0} \rangle + \lambda \sum_{m \neq n} \frac{| m_{0} \rangle \langle m_{0} | V | n_{0} \rangle}{E_{n, 0} - E_{m, 0}} , \qquad \text{(25.1)}
```

because the denominator vanishes at $`m = k`$.

The solution is to restrict our attention to the degenerate subspace and then diagonalize the perturbation on this subspace. Within the subspace of degenerate states of the unperturbed Hamiltonian of energy $`E_{n, 0}`$ (referred to as the _degenerate manifold of_ $`E_{n, 0}`$), we diagonalize $`V`$. Within this subspace, $`H_{0} \propto 𝟙`$ by definition (since every state in this space has the same energy eigenvalue). Thus, $`PH_{0} P \propto 𝟙`$, where $`P`$ is the projector onto the degenerate subspace, and so $`PH_{0} P`$ commutes with $`PVP`$. We can then diagonalize the projected $`V`$ simultaneously with the projected $`H_{0}`$. In the orthonormal basis that diagonalizes $`PVP`$, the off-diagonal matrix elements of $`PVP`$ are zero, so we can return to using the formulas of ordinary perturbation theory. The terms where $`E_{n, 0} - E_{k, 0}`$ vanish do not occur, as the numerator also vanishes.

**25.1.1 Linear Stark Effect**

As an example, consider an atom in an electric field. In the case of a hydrogen atom, we found that the energy of the electron in the atom changed quadratically in the electric field (for small electric field). This was the phenomenon known as the quadratic Stark effect. Now we will discuss a situation in which the energy changes linearly in the applied electric field.

Let us choose $`\boldsymbol{E} = E \hat{\boldsymbol{z}}`$. Now, we consider the $`n = 2`$ levels of a hydrogenic atom. There are four degenerate states (ignoring spin) of the form $`| n,\ell ,m \rangle`$, which are

<a id="eq-25.2"></a>

```math
\underbrace{| 2 , 1 , 1 \rangle , \quad | 2 , 1 , 0 \rangle , \quad | 2 , 1 , - 1 \rangle}_{2 p} , \quad \underbrace{| 2 , 0 , 0 \rangle}_{2 s} . \qquad \text{(25.2)}
```

Our perturbation is $`V = - eE z`$. Consider $`V`$ in the subspace of the four $`n = 2`$ levels. We need to compute

<a id="eq-25.3"></a>

```math
\langle 2 ,\ell^{\prime} ,m^{\prime} | z | 2 ,\ell ,m \rangle . \qquad \text{(25.3)}
```

Because $`[ z,J_{z} ] = 0`$, we have

<a id="eq-25.4"></a>

```math
0 = \langle 2 ,\ell^{\prime} ,m^{\prime} | ( zJ_{z} - J_{z} z ) | 2 ,\ell ,m \rangle = ( m - m^{\prime} ) \langle 2 ,\ell^{\prime} ,m^{\prime} | z | 2 ,\ell ,m \rangle . \qquad \text{(25.4)}
```

Thus,

<a id="eq-25.5"></a>

```math
\langle 2 ,\ell^{\prime} ,m^{\prime} | z | 2 ,\ell ,m \rangle = 0 , \quad \text{ if } m^{\prime} \neq m. \qquad \text{(25.5)}
```

Note also that under parity, $`z \to - z`$, so

<a id="eq-25.6"></a>

```math
\langle n,\ell ,m^{\prime} | z | n,\ell ,m \rangle = 0 , \qquad \text{(25.6)}
```

i.e., we will only find a non-vanishing matrix element for $`\ell^{\prime} \neq \ell`$.

<div align="right"><a href="pdf/MIT8_321F17_lec25.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 106]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p107" href="pdf/MIT8_321F17_lec25.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 107]</sup></a> <sup>Lecture 25 8.321 Quantum Theory I, Fall 2017</sup>

Thus, the only non-vanishing matrix elements are

<a id="eq-25.7"></a>

```math
\langle 2 , 1 , 0 | z | 2 , 0 , 0 \rangle = \langle 2 , 0 , 0 | z | 2 , 1 , 0 \rangle^{*} . \qquad \text{(25.7)}
```

We can compute these entries exactly, because we know the hydrogen atom wavefunctions. Explicitly, we find

<a id="eq-25.8"></a>

```math
V = \begin{pmatrix} 0 & 3 ea_{0} E & 0 & 0 \\ 3 ea_{0} E & 0 & 0 & 0 \\ 0 & 0 & 0 & 0 \\ 0 & 0 & 0 & 0 \end{pmatrix} , \qquad \text{(25.8)}
```

where $`a_{0}`$ is the Bohr radius. This matrix has eigenvalues 0$`, 0 , \pm 3 ea_{0} E`$. Specifically, the states $`| 2 , 1 , 1`$ and 2$`\rangle \quad | , 1 , - \rangle 1`$ have no energy shift, while the state $`( | 2 , 0 , 0 \rangle + | 2 , 1 , 0 \rangle ) / \sqrt{2}`$ has shift +3$`ea_{0} E`$ and the state $`( | 2 , 0 , 0 \rangle - | 2 , 1 , 0 \rangle ) / \sqrt{2}`$ has shift $`- 3 ea_{0} E`$. This energy shift is linear in the strength of the electric field, hence the effect is called the linear Stark effect.

In general, it may be the case that diagonalizing $`V`$ in the space of degenerate states does not split the degeneracy. In such a case, we must go to higher order in perturbation theory, until we are able to successfully split the degeneracy, after which point we can proceed by non-degenerate perturbation theory. If $`PVP`$ does not split the degeneracy, then at the next order we will be considering operators of the form

<a id="eq-25.9"></a>

<!-- pdf2md:fix PVP + \sum_{E_{m} m \neq E_{0}} P \frac{V | m \rangle \langle m | V}{E_{0} - E_{m}} P. \qquad \text{(25.9)} -->

```math
PVP + \sum_{\substack{m \\ E_{m} \neq E_{0}}} P \frac{V | m \rangle \langle m | V}{E_{0} - E_{m}} P. \qquad \text{(25.9)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** Under the sum sign the page has two rows, m and the condition E_m ≠ E_0; they had come out as one row, “E_m m ≠ E_0”.

<a id="02-25-2-time-dependent-perturbation-theory"></a>

## 25.2 Time-Dependent Perturbation Theory

We now consider time-dependent perturbations to the Hamiltonian. We begin with the Schrödinger equation,

<a id="eq-25.10"></a>

```math
i \hbar \frac{d}{d t} | \psi ( t ) \rangle = H | \psi ( t ) \rangle , \qquad \text{(25.10)}
```

with

<a id="eq-25.11"></a>

```math
H = H_{0} + H_{1} ( t ) , \qquad \text{(25.11)}
```

where $`H_{0}`$ has a known spectrum and $`H_{1}`$ is some weak, time-dependent perturbation.

We may want to compute the probability that the initial $`H_{0}`$ eigenstate $`| i \rangle`$ transitions to the final $`H_{0}`$ eigenstate $`| f \rangle`$ in time $`t`$. If $`H_{1} = 0`$, then the solution to the Schrödinger equation is of the form

<a id="eq-25.12"></a>

```math
| \psi ( t ) \rangle = \sum_{n} c_{n} e^{- iE_{n, 0} t/ \hbar} | n_{0} \rangle , \qquad \text{(25.12)}
```

where the $`c_{n}`$ are time-independent. If $`H_{1} ( t ) \neq 0`$, then there is additional time dependence coming from the perturbation; we can still expand any state in the basis of unperturbed energy eigenstates, so we can write the solutions to the Schrödinger equation in the form

<a id="eq-25.13"></a>

```math
| \psi ( t ) \rangle = \sum_{n} c_{n} ( t ) e^{- iE_{n, 0} t/ \hbar} | n_{0} \rangle , \qquad \text{(25.13)}
```

where the coefficients $`c_{n} ( t )`$ are now functions of time. We could absorb the time dependence in the exponential into the coefficients $`c_{n} ( t )`$, but it is notationally convenient not to do so.

Applying the Schrödinger equation to Eq. ([25.13](#eq-25.13)),

<a id="eq-25.14"></a>

```math
( i \hbar \partial_{t} - H_{0} - H_{1} ) | \psi ( t ) \rangle = 0 , \qquad \text{(25.14)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec25.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 107]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p108" href="pdf/MIT8_321F17_lec25.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 108]</sup></a> <sup>Lecture 25 8.321 Quantum Theory I, Fall 2017</sup>

we are left with

<a id="eq-25.15"></a>

```math
\sum_{n} [ i \hbar \partial_{t} c_{n} ( t ) - H_{1} ( t ) c_{n} ( t ) ] e^{- iE_{n, 0} t/ \hbar} | n_{0} \rangle = 0 . \qquad \text{(25.15)}
```

Taking the inner product with

<a id="eq-25.16"></a>

```math
\langle f_0|e^{iE_{f_0}t/\hbar}\,, \qquad \text{(25.16)}
```

we arrive at

<a id="eq-25.17"></a>

```math
i \hbar \frac{d c_{f}}{d t} = \sum_{n} \langle f_{0} | H_{1} ( t ) | n_{0} \rangle e^{i\omega_{f n} t} c_{n} ( t ) , \qquad \text{(25.17)}
```

where

<a id="eq-25.18"></a>

```math
\omega_{f n} = \frac{E_{f, 0} - E_{n, 0}}{\hbar} . \qquad \text{(25.18)}
```

We can recognize this as a concrete example of working in the interaction picture; we have removed the time-dependence due to the unperturbed Hamiltonian, so the only time-dependence we see remaining comes from $`H_{1}`$.

What we have done so far is exact. We now assume that $`| \psi ( t = t_{0} ) \rangle = | i \rangle`$ and solve perturbatively in $`H_{1}`$. In the initial state,

<a id="eq-25.19"></a>

```math
c_{n} ( t = t_{0} ) = \delta_{ni} . \qquad \text{(25.19)}
```

At first order, we then have

<a id="eq-25.20"></a>

```math
\frac{d c_{f}}{d t} = - \frac{i}{\hbar} \langle f_{0} | H_{1} ( t ) | i_{0} \rangle e^{i\omega_{fi} t} , \qquad \text{(25.20)}
```

which can be integrated to yield

<a id="eq-25.21"></a>

```math
c_{fi} = \delta_{fi} - \frac{i}{\hbar} \int_{t_{0}}^{t} d t^{\prime} \langle f_{0} | H_{1} ( t^{\prime} ) | i_{0} \rangle e^{i\omega_{f i} t^{\prime}} . \qquad \text{(25.21)}
```

This is the transition amplitude between the states $`| i_{0} \rangle`$ and $`| f_{0} \rangle`$ to first order in the perturbation $`H_{1}`$.

**25.2.1 SHO in a Time-Dependent Electric Field**

Consider a simple harmonic oscillator in a time-dependent electric field

<a id="eq-25.22"></a>

```math
\epsilon ( t ) = \epsilon_{0} e^{- t^{2} /\tau^{2}} . \qquad \text{(25.22)}
```

The Hamiltonian is

<a id="eq-25.23"></a>

```math
H = \frac{p^{2}}{2 m} + \frac{1}{2} m\omega^{2} x^{2} - ex\epsilon ( t ) . \qquad \text{(25.23)}
```

If our initial state is the ground state, $`| i \rangle = | 0 \rangle`$, then we want to compute the transition amplitude to the state $`| n \rangle`$ after a time $`t`$. To first order, we find this probability to be

<a id="eq-25.24"></a>

```math
P_{0 \to n} ( t ) = \frac{1}{\hbar^{2}} \left| \int_{-\infty}^{t} d t^{\prime} \langle n | H_{1} ( t^{\prime} ) | 0 \rangle e^{i\omega nt^{\prime}} \right|^{2} , \quad n \neq 0 . \qquad \text{(25.24)}
```

Here, we have used $`E_{n, 0} - E_{0 , 0} = \omega n`$ for the SHO. In the limit $`t \to \infty`$, this becomes

<a id="eq-25.25"></a>

```math
P_{0 \to n} ( t \to \infty ) = \frac{1}{\hbar^{2}} \left| \int_{-\infty}^{\infty} d t^{\prime} \langle n | H_{1} ( t^{\prime} ) | 0 \rangle e^{i\omega nt^{\prime}} \right|^{2} , \quad n \neq 0 . \qquad \text{(25.25)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec25.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 108]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p109" href="pdf/MIT8_321F17_lec25.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 109]</sup></a> <sup>Lecture 25 8.321 Quantum Theory I, Fall 2017</sup>

We can write the perturbation in the form

<a id="eq-25.26"></a>

```math
H_{1} ( t ) = - e\epsilon ( t ) \sqrt{\frac{\hbar}{2 m\omega}} \left( a + a^{\dagger} \right) , \qquad \text{(25.26)}
```

and so we find

<a id="eq-25.27"></a>

```math
P_{0\to n}(t\to\infty) = \frac{e^2}{2m\omega\hbar} \left| \int_{-\infty}^{\infty} dt' \, \epsilon(t') e^{i\omega nt'} \langle n | \left( a + a^{\dagger} \right) | 0 \rangle \right|^2, \quad n \neq 0. \qquad \text{(25.27)}
```

Because $`a | 0 \rangle = 0`$ and $`a^{\dagger} | 0 \rangle = | 1 \rangle`$, we see that to this order, $`P_{0 \to n} = 0`$ for $`n> 1`$. For $`n = 1`$, we find

<a id="eq-25.28"></a>

```math
\begin{aligned} P_{0 \to 1} ( t \to \infty ) &= \frac{e^{2}}{2 m \hbar \omega} \left| \int_{-\infty}^{\infty} d t^{\prime} e^{i\omega t^{\prime}} \epsilon_{0} e^{- t^{2} /\tau^{2}} \right|^{2} \\ &= \frac{\pi e^{2} \epsilon_{0}^{2}}{2 m \hbar \omega} \tau^{2} e^{- \omega^{2} \tau^{2} / 4} . \end{aligned} \qquad \text{(25.28)}
```

If we work to higher orders, we will find nonzero transitions to higher excitation states $`| n \rangle`$. Note that $`P_{0 \to 1}`$ is small both for $`\omega \tau`$ 1 (slow pulse) and $`\omega \tau`$ 1 (fast ulse), and peaks whenp $`\omega \tau \sim 1`$.

**25.2.2 Second-Order Transition Amplitude**

Iterating the solution for $`c_{n} ( t )`$ to next order, we find

<a id="eq-25.29"></a>

```math
c_{n}^{( 2 )} ( t ) = \left( - \frac{i}{\hbar} \right)^{2} \sum_{m} \int_{t_{0}}^{t} d t^{\prime} \int_{t_{0}}^{t^{\prime}} d t^{\prime \prime} e^{i\omega_{nm} t^{\prime}} H_{1 ,nm} ( t^{\prime} ) e^{i\omega_{mi} t^{\prime \prime}} H_{1 ,mi} ( t^{\prime \prime} ) , \qquad \text{(25.29)}
```

where

<a id="eq-25.30"></a>

```math
H_{1 ,jk} ( t ) = \langle j | H_{1} ( t ) | k \rangle . \qquad \text{(25.30)}
```

Incorporating the higher-order terms, the transition probability is

<a id="eq-25.31"></a>

```math
P_{i \to n} = \left| c_{n}^{( 1 )} ( t ) + c_{n}^{( 2 )} ( t ) + \cdots \right|^{2} . \qquad \text{(25.31)}
```


---

[← Lecture 24 Notes](23-lecture-24-notes.md) · [Contents](00-contents.md) · [Lecture 26 Notes →](25-lecture-26-notes.md)
