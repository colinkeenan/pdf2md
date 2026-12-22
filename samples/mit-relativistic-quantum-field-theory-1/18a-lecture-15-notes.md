<!-- pdf2md:added -->
[← Lecture 14 Notes](17a-lecture-14-notes.md) · [Contents](00-contents.md) · [Lecture 15: transcript](18-lecture-15-classical-solutions-of-dirac-equations.md) · [Lecture 16 Notes →](19a-lecture-16-notes.md)

---

# Lecture 15 Notes

<sup>Lecture 15 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=RAyFaeJCYWA), the text between them is rewritten from the [transcript](18-lecture-15-classical-solutions-of-dirac-equations.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-15-apr-3-2023"></a>Lecture 15 (Apr. 3, 2023)

_Classical solutions of the Dirac equation: a complete set of plane-wave solutions and their normalization, the non-relativistic and ultra-relativistic limits, useful spinor relations, projectors onto the positive and negative energy solutions. Quantization of the Dirac theory: the canonical momentum, the Hamiltonian, and why commutators must be replaced by anticommutators._

<a id="s-15-1"></a>

## 15.1 Recap: Plane-Wave Solutions in the Rest Frame

<sup>[▶ 0:11](https://www.youtube.com/watch?v=RAyFaeJCYWA&t=11s)</sup>

Before the break we introduced the Dirac equation, showed that it is Lorentz covariant, and started to talk about its classical solutions: finding the complete set of solutions is the necessary step for quantizing the theory. (On the board this part is headed "4.2 Classical solutions of Dirac eq".) Recall that the Dirac equation is

<a id="eq-15.1"></a>

```math
( \gamma^{\mu} \partial_{\mu} - m ) \psi = 0 , \qquad \text{(15.1)}
```

where the gamma matrices are $`4 \times 4`$ matrices and $`\psi`$ is a complex vector with four components. Just from setting up the equation and from the properties of the gamma matrices we already know that it has solutions proportional to plane waves,

<a id="eq-15.2"></a>

```math
\psi ( x ) \propto e^{i k \cdot x} , \qquad k^{2} = - m^{2} , \qquad k^{\mu} = ( \omega_{\vec{k}} , \vec{k} ) . \qquad \text{(15.2)}
```

Our goal is to find the prefactors. We always take $`k`$ to have a positive time component, and we separate the solutions into two kinds,

<a id="eq-15.3"></a>

```math
\psi^{( + )} ( x ) = u ( k ) \, e^{i k \cdot x} , \qquad \psi^{( - )} ( x ) = v ( k ) \, e^{- i k \cdot x} . \qquad \text{(15.3)}
```

The first is called the positive energy solution, the second the negative energy solution. These are just names: they do not mean that the solutions have positive or negative energy, only which sign stands in the exponent. Inserting [(15.3)](#eq-15.3) into the Dirac equation gives algebraic equations for $`u`$ and $`v`$,

<a id="eq-15.4"></a>

```math
( i {k\!\!\!/} - m ) \, u = 0 , \qquad ( i {k\!\!\!/} + m ) \, v = 0 , \qquad \text{(15.4)}
```

with the notation $`{k\!\!\!/} = \gamma^{\mu} k_{\mu}`$. These are just linear equations, and in principle one can simply solve them. But there are tricks that make the solution more transparent. There are two methods of finding $`u`$ and $`v`$.

**The first method** is to go to the rest frame first, where the spatial momentum is zero,

<a id="eq-15.5"></a>

```math
k_{( 0 )}^{\mu} = ( m , \vec{0} ) . \qquad \text{(15.5)}
```

There the equations become particularly simple. Before solving them we must specify the gamma matrices. We will use

<a id="eq-15.6"></a>

```math
\gamma^{0} = \begin{pmatrix} i & 0 \\ 0 & - i \end{pmatrix} , \qquad \gamma^{i} = \begin{pmatrix} 0 & i \sigma^{i} \\ - i \sigma^{i} & 0 \end{pmatrix} , \qquad \text{(15.6)}
```

where each entry is a $`2 \times 2`$ block. As discussed before, there are many different choices of gamma matrices, and some are convenient for certain purposes. As we will see, this one makes the non-relativistic limit manifest.

In the rest frame, with $`u^{( 0 )}`$ and $`v^{( 0 )}`$ denoting the solutions there, the equations [(15.4)](#eq-15.4) become

<a id="eq-15.7"></a>

```math
( i \gamma^{0} + 1 ) \, u^{( 0 )} = 0 , \qquad ( i \gamma^{0} - 1 ) \, v^{( 0 )} = 0 . \qquad \text{(15.7)}
```

Moving the constant to the right-hand side, these are eigenvalue equations: $`u^{( 0 )}`$ and $`v^{( 0 )}`$ are eigenvectors of $`\gamma^{0}`$. Since $`\gamma^{0}`$ is a $`4 \times 4`$ matrix with two eigenvalues, each of $`u`$ and $`v`$ has two independent solutions,

<a id="eq-15.8"></a>

```math
u_{1}^{( 0 )} = \begin{pmatrix} 1 \\ 0 \\ 0 \\ 0 \end{pmatrix} , \qquad u_{2}^{( 0 )} = \begin{pmatrix} 0 \\ 1 \\ 0 \\ 0 \end{pmatrix} , \qquad v_{1}^{( 0 )} = \begin{pmatrix} 0 \\ 0 \\ 1 \\ 0 \end{pmatrix} , \qquad v_{2}^{( 0 )} = \begin{pmatrix} 0 \\ 0 \\ 0 \\ 1 \end{pmatrix} . \qquad \text{(15.8)}
```

Since the equations are linear, one can take arbitrary linear superpositions of $`u_{1}^{( 0 )}`$ and $`u_{2}^{( 0 )}`$, and likewise of $`v_{1}^{( 0 )}`$ and $`v_{2}^{( 0 )}`$.

For general $`k`$, the solutions are then obtained by a Lorentz transformation,

<a id="eq-15.9"></a>

```math
u ( k ) = S ( \Lambda ) \, u^{( 0 )} , \qquad v ( k ) = S ( \Lambda ) \, v^{( 0 )} , \qquad \text{where} \quad k = \Lambda k^{( 0 )} . \qquad \text{(15.9)}
```

Here $`S ( \Lambda )`$ is, in our notation, the Lorentz transformation acting on spinors, and $`\Lambda`$ is the Lorentz transformation that takes $`k^{( 0 )}`$ to $`k`$. In practice, given an arbitrary $`k`$, one first has to work out $`\Lambda`$ and then $`S ( \Lambda )`$. That is possible, but takes some effort. This is more or less where we stopped before the break.

<a id="s-15-2"></a>

## 15.2 A Simpler Construction of the Solutions

<sup>[▶ 9:17](https://www.youtube.com/watch?v=RAyFaeJCYWA&t=557s)</sup>

**Alternatively**, there is a shortcut. It starts from an identity. Consider $`{k\!\!\!/}^{2}`$ (you have done something similar in [problem set 7](51-problem-set-7.md)). By definition, and using the properties of the gamma matrices,

<a id="eq-15.10"></a>

```math
{k\!\!\!/}^{2} = k_{\mu} \gamma^{\mu} \, k_{\nu} \gamma^{\nu} = k^{2} = - m^{2} , \qquad \text{(15.10)}
```

where the last step holds because we are looking at on-shell solutions. The two operators that appear in the equations [(15.4)](#eq-15.4) for $`u`$ and $`v`$ therefore multiply to zero:

<a id="eq-15.11"></a>

```math
( i {k\!\!\!/} + m ) ( i {k\!\!\!/} - m ) = - {k\!\!\!/}^{2} - m^{2} = 0 . \qquad \text{(15.11)}
```

Now we can immediately write down solutions. Take $`u = N ( i {k\!\!\!/} + m ) \, \tilde{u}`$ with some arbitrary spinor $`\tilde{u}`$ and a normalization constant $`N`$: because of [(15.11)](#eq-15.11) the equation for $`u`$ is automatically satisfied. In the same way $`v = N ( - i {k\!\!\!/} + m ) \, \tilde{v}`$ automatically satisfies the equation for $`v`$. We know that there are only two independent solutions for each of $`u`$ and $`v`$, so we can choose a basis by taking for the arbitrary spinors the rest-frame solutions [(15.8)](#eq-15.8):

<a id="eq-15.12"></a>

```math
u_{s} = N ( i {k\!\!\!/} + m ) \, u_{s}^{( 0 )} , \qquad v_{s} = N ( - i {k\!\!\!/} + m ) \, v_{s}^{( 0 )} , \qquad s = 1 , 2 . \qquad \text{(15.12)}
```

The reason for this choice is that it is consistent with the rest frame: one easily checks that for $`k = k^{( 0 )}`$ the expressions [(15.12)](#eq-15.12) essentially reduce to $`u_{s}^{( 0 )}`$ and $`v_{s}^{( 0 )}`$. $`N`$ is a normalization constant, and $`\{ u_{s} , v_{s} \}`$ is a basis of solutions. We can be sure that the basis is complete, because we already know the solutions in the rest frame and we have just the right number of independent solutions.

Taking the conjugate, one finds $`u^{\dagger}`$, $`v^{\dagger}`$ or $`\bar{u}`$, $`\bar{v}`$. Recall the notation $`\bar{u}_{s} = u_{s}^{\dagger} \gamma^{0}`$. With $`N`$ taken to be real, and using the properties of the gamma matrices,

<a id="eq-15.13"></a>

```math
\bar{u}_{s} ( k ) = N \, \bar{u}_{s}^{( 0 )} ( i {k\!\!\!/} + m ) , \qquad \bar{v}_{s} ( k ) = N \, \bar{v}_{s}^{( 0 )} ( - i {k\!\!\!/} + m ) . \qquad \text{(15.13)}
```

Using [(15.11)](#eq-15.11) again, one easily checks that $`u`$ and $`v`$ are orthogonal in the following sense:

<a id="eq-15.14"></a>

```math
\bar{u}_{r} v_{s} = \bar{v}_{r} u_{s} = 0 , \qquad r , s = 1 , 2 . \qquad \text{(15.14)}
```

We still need to fix the normalization of $`u`$ and $`v`$. We will use the convention

<a id="eq-15.15"></a>

```math
\bar{u}_{r} ( k ) \, u_{s} ( k ) = 2 i m \, \delta_{r s} , \qquad \bar{v}_{r} ( k ) \, v_{s} ( k ) = - 2 i m \, \delta_{r s} . \qquad \text{(15.15)}
```

The $`2 m`$ is just a convention, chosen for convenience. Solutions with different values of $`r`$ and $`s`$ are orthogonal to each other: one sees this already in the rest frame from [(15.8)](#eq-15.8), and one can check it in general with the identity [(15.11)](#eq-15.11). When $`r`$ and $`s`$ are the same, we normalize to $`2 m`$. From this one deduces

<a id="eq-15.16"></a>

```math
N = \frac{1}{\sqrt{E + m}} , \qquad E = \omega_{\vec{k}} . \qquad \text{(15.16)}
```

From now on we also use the notation $`E`$ for the energy $`\omega_{\vec{k}}`$.

> [!NOTE]
> **Note by Claude.** The lecture leaves these checks to the reader. With [(15.12)](#eq-15.12), [(15.13)](#eq-15.13) and $`{k\!\!\!/}^{2} = - m^{2}`$: $`\bar{u}_{r} v_{s} = N^{2} \, \bar{u}_{r}^{( 0 )} ( i {k\!\!\!/} + m ) ( - i {k\!\!\!/} + m ) v_{s}^{( 0 )} = N^{2} \, \bar{u}_{r}^{( 0 )} ( {k\!\!\!/}^{2} + m^{2} ) v_{s}^{( 0 )} = 0`$. For the normalization, $`( i {k\!\!\!/} + m )^{2} = 2 m ( i {k\!\!\!/} + m )`$, and with the matrices [(15.6)](#eq-15.6) and $`k_{0} = - E`$ one finds $`\bar{u}_{r}^{( 0 )} ( i {k\!\!\!/} + m ) u_{s}^{( 0 )} = i ( E + m ) \delta_{r s}`$. So $`\bar{u}_{r} u_{s} = 2 i m \, ( E + m ) N^{2} \, \delta_{r s}`$, which is [(15.15)](#eq-15.15) for $`N^{2} = 1 / ( E + m )`$. The same steps with $`- i {k\!\!\!/}`$ give $`\bar{v}_{r} v_{s} = - 2 i m \, ( E + m ) N^{2} \, \delta_{r s}`$.

This gives a complete basis of solutions of the Dirac equation. To get some intuition, let us write them down explicitly. We know $`u_{s}^{( 0 )}`$, $`v_{s}^{( 0 )}`$ and $`N`$, so we can just insert the gamma matrices [(15.6)](#eq-15.6) into [(15.12)](#eq-15.12). In that basis one finds

<a id="eq-15.17"></a>

```math
u_{s} ( k ) = \begin{pmatrix} \sqrt{E + m} \; \xi_{s} \\[1ex] \dfrac{\vec{\sigma} \cdot \vec{k}}{\sqrt{E + m}} \, \xi_{s} \end{pmatrix} , \qquad v_{s} ( k ) = \begin{pmatrix} \dfrac{\vec{\sigma} \cdot \vec{k}}{\sqrt{E + m}} \, \xi_{s} \\[1ex] \sqrt{E + m} \; \xi_{s} \end{pmatrix} , \qquad s = 1 , 2 , \qquad \text{(15.17)}
```

where the $`\xi_{s}`$ are two-component vectors,

<a id="eq-15.18"></a>

```math
\xi_{1} = \begin{pmatrix} 1 \\ 0 \end{pmatrix} , \qquad \xi_{2} = \begin{pmatrix} 0 \\ 1 \end{pmatrix} , \qquad \text{(15.18)}
```

and $`\vec{\sigma} = ( \sigma_{1} , \sigma_{2} , \sigma_{3} )`$ are the Pauli matrices. In the rest frame, $`\vec{k} = 0`$, only the upper half of $`u`$ is left, with $`( 1 , 0 )`$ and $`( 0 , 1 )`$, and only the lower half of $`v`$, again with $`( 1 , 0 )`$ and $`( 0 , 1 )`$. This is consistent with the rest-frame result [(15.8)](#eq-15.8).

From the questions: how do we know that the normalization constant is the same for $`u`$ and $`v`$? At the stage of [(15.12)](#eq-15.12) we do not; in principle one should write $`N_{1}`$ and $`N_{2}`$. But the equations are symmetric and the normalization constant does not depend on the sign of $`m`$, so in the end the two are the same.

<a id="s-15-3"></a>

## 15.3 Remarks on the Solutions

<sup>[▶ 22:07](https://www.youtube.com/watch?v=RAyFaeJCYWA&t=1327s)</sup>

It is very useful to be familiar with the properties of these solutions. Later, in Feynman diagram calculations that involve fermions such as electrons, the solutions are no longer just plane waves: $`u`$ and $`v`$ enter the calculations, and knowing their properties helps.

**15.3.1 The Non-Relativistic Limit**

<sup>[▶ 23:17](https://www.youtube.com/watch?v=RAyFaeJCYWA&t=1397s)</sup>

The non-relativistic limit is

<a id="eq-15.19"></a>

```math
\frac{| \vec{k} |}{m} \to 0 , \qquad E \approx m . \qquad \text{(15.19)}
```

We expand [(15.17)](#eq-15.17) in $`1 / m`$. The entries with $`\vec{\sigma} \cdot \vec{k}`$ are of order $`| \vec{k} | / \sqrt{m}`$, of higher order than the entries $`\sqrt{E + m}`$, which are of order $`\sqrt{m}`$, and can be ignored. To leading order,

<a id="eq-15.20"></a>

```math
u_{s} ( k ) = \sqrt{2 m} \begin{pmatrix} \xi_{s} \\ 0 \end{pmatrix} , \qquad v_{s} ( k ) = \sqrt{2 m} \begin{pmatrix} 0 \\ \xi_{s} \end{pmatrix} . \qquad \text{(15.20)}
```

Look at the positive energy solutions. Taking linear superpositions of the basis $`\xi_{s}`$, in the non-relativistic limit $`u ( k )`$ reduces to an arbitrary two-component complex vector. This should remind you of how a spin-$`\tfrac{1}{2}`$ particle is described in non-relativistic quantum mechanics: its wave function is precisely a two-component vector. So this is exactly as the wave-function description of a spin-$`\tfrac{1}{2}`$ particle in non-relativistic quantum mechanics.

We will not go through it here, but one can show that in the non-relativistic limit the solutions decouple: when one solves the equation, in the end only one half of the solution remains, the positive energy one, and one is left with two components only.

This is the first indication that the Dirac theory is likely to describe a spin-$`\tfrac{1}{2}`$ particle.

**15.3.2 The Ultra-Relativistic Limit**

<sup>[▶ 27:25](https://www.youtube.com/watch?v=RAyFaeJCYWA&t=1645s)</sup>

The second limit is the one in which the energy is much greater than the mass. We also introduce the unit vector $`\hat{k}`$ along the direction of $`\vec{k}`$:

<a id="eq-15.21"></a>

```math
E \gg m , \qquad E \approx | \vec{k} | , \qquad \hat{k} = \frac{\vec{k}}{| \vec{k} |} . \qquad \text{(15.21)}
```

Now we expand [(15.17)](#eq-15.17) for small $`m`$. To leading order the solutions simplify to

<a id="eq-15.22"></a>

```math
u_{s} ( k ) = \sqrt{E} \begin{pmatrix} \xi_{s} \\ \vec{\sigma} \cdot \hat{k} \, \xi_{s} \end{pmatrix} , \qquad v_{s} ( k ) = \sqrt{E} \begin{pmatrix} \vec{\sigma} \cdot \hat{k} \, \xi_{s} \\ \xi_{s} \end{pmatrix} . \qquad \text{(15.22)}
```

It is not manifest, but there is something very special about these simplified expressions. The general $`u`$ and $`v`$ of [(15.17)](#eq-15.17) are linearly independent: no linear superposition of the $`u_{s}`$ gives a $`v`$, and no superposition of the $`v_{s}`$ gives a $`u`$. In this limit, however, the two are linearly related. To see this, use the identity

<a id="eq-15.23"></a>

```math
( \vec{\sigma} \cdot \hat{k} )^{2} = \hat{k}^{2} = 1 , \qquad \text{(15.23)}
```

which is the analog of [(15.10)](#eq-15.10) for the Pauli matrices, follows in the same way from their properties, and equals $`1`$ because $`\hat{k}`$ is a unit vector. Now let

<a id="eq-15.24"></a>

```math
\eta_{s} = \vec{\sigma} \cdot \hat{k} \, \xi_{s} . \qquad \text{(15.24)}
```

Then $`v_{s}`$ can be written in exactly the form of $`u_{s}`$, with $`\xi_{s}`$ replaced by $`\eta_{s}`$:

<a id="eq-15.25"></a>

```math
v_{s} = \sqrt{E} \begin{pmatrix} \eta_{s} \\ \vec{\sigma} \cdot \hat{k} \, \eta_{s} \end{pmatrix} . \qquad \text{(15.25)}
```

This is the same as [(15.22)](#eq-15.22): the upper entry is the definition of $`\eta_{s}`$, and in the lower entry $`( \vec{\sigma} \cdot \hat{k} )^{2} \xi_{s} = \xi_{s}`$. But $`\eta_{s}`$ is a linear superposition of the $`\xi_{s}`$. So in this limit $`v_{s} ( k )`$ is a linear superposition of the $`u_{s}`$: they are not linearly independent.

This should not come as a surprise. When we derived the Dirac equation, we found that for non-zero $`m`$ the required properties can only be satisfied with four-dimensional matrices, so that $`\psi`$ has four components. But we also mentioned that in the massless case, $`m = 0`$, two components are enough. So the massless Dirac equation has only two independent solutions. The ultra-relativistic limit is just like the massless limit: the energy is much greater than the mass, and the effect of the mass can be neglected. The linear dependence is consistent with the fact that the massless Dirac equation only requires two components rather than four.

From the questions:

- In the ultra-relativistic limit $`u`$ and $`v`$ are linearly related; does $`\bar{v}_{r} u_{s} = 0`$ still hold, and does that mean that this product is not to be thought of as an inner product on the space of spinors? One has to be careful in taking the limit of the relations [(15.14)](#eq-15.14) and [(15.15)](#eq-15.15). The limit is subtle because they are normalized with $`m`$: the normalization has to be changed when one goes to the massless case.

> [!NOTE]
> **Note by Claude.** The lecturer did not remember the details. They can be read off from [(15.22)](#eq-15.22). With $`\gamma^{0}`$ of [(15.6)](#eq-15.6), $`\bar{u}_{r} u_{s} = u_{r}^{\dagger} \gamma^{0} u_{s} = i E \left( \xi_{r}^{\dagger} \xi_{s} - \xi_{r}^{\dagger} ( \vec{\sigma} \cdot \hat{k} )^{2} \xi_{s} \right) = 0`$: to leading order every product with a bar vanishes, in agreement with [(15.15)](#eq-15.15), where the right-hand side $`2 i m`$ is small compared with the size $`E`$ of the single terms. So $`\bar{v}_{r} u_{s} = 0`$ does not contradict the linear dependence. For a spinor $`w`$ with upper two components $`\varphi`$ and lower two components $`\chi`$, the product is $`\bar{w} w = i \, ( \varphi^{\dagger} \varphi - \chi^{\dagger} \chi )`$: it is not positive definite, and a non-zero spinor can be orthogonal to itself in this sense.

**15.3.3 Some Useful Relations**

<sup>[▶ 35:50](https://www.youtube.com/watch?v=RAyFaeJCYWA&t=2150s)</sup>

Some other relations will be useful later, when we do actual calculations. The first is

<a id="eq-15.26"></a>

```math
u_{r}^{\dagger} ( \vec{k} ) \, u_{s} ( \vec{k} ) = 2 E \, \delta_{r s} , \qquad v_{r}^{\dagger} ( \vec{k} ) \, v_{s} ( \vec{k} ) = 2 E \, \delta_{r s} . \qquad ( * ) \qquad \text{(15.26)}
```

Again different $`r`$ and $`s`$ are orthogonal. Compare with [(15.15)](#eq-15.15): there we have a bar, that is, an additional $`\gamma^{0}`$, and there it is $`2 m`$ where here it is $`2 E`$. There is also an additional $`i`$ in [(15.15)](#eq-15.15), because of the $`\gamma^{0}`$: since $`( \gamma^{0} )^{2} = - 1`$, the eigenvalues of $`\gamma^{0}`$ are pure imaginary.

Since everything is on-shell, we only need to specify the spatial momentum, which is easier for the notation of the next relation. With a dagger instead of a bar, $`u_{r}`$ and $`v_{s}`$ turn out to be orthogonal when the spatial momentum of one of them is reversed:

<a id="eq-15.27"></a>

```math
u_{r}^{\dagger} ( \vec{k} ) \, v_{s} ( - \vec{k} ) = v_{r}^{\dagger} ( \vec{k} ) \, u_{s} ( - \vec{k} ) = 0 . \qquad ( * * ) \qquad \text{(15.27)}
```

Note that, at the same momentum,

<a id="eq-15.28"></a>

```math
u_{r}^{\dagger} ( \vec{k} ) \, v_{s} ( \vec{k} ) \neq 0 . \qquad \text{(15.28)}
```

With the dagger, $`u`$ and $`v`$ at the same momentum are not orthogonal. Only the relation with the bar, [(15.14)](#eq-15.14), and the relation [(15.27)](#eq-15.27) with $`- \vec{k}`$ are orthogonality relations (and likewise for their conjugates).

All these relations can be checked with the explicit expressions [(15.17)](#eq-15.17). Those expressions depend on the explicit form of the gamma matrices: with a different set of gamma matrices one gets different forms, although physically they are all equivalent. Remarkably, the relations $`( * )`$ and $`( * * )`$ are independent of the choice of the representation of the $`\gamma^{\mu}`$. They are universal. This is very useful: in a calculation one does not have to worry about which gamma matrices one has chosen. One can derive them abstractly, using only the Dirac equation itself and the general properties of the gamma matrices, without any explicit representation. That takes a few minutes and we skip it; Peskin has a derivation. But you should remember these relations.

From the questions:

- Does the normalization [(15.15)](#eq-15.15), or the orthogonality [(15.14)](#eq-15.14) with the bar, depend on the representation? No. The normalization [(15.15)](#eq-15.15) is our definition, and [(15.14)](#eq-15.14) follows from general expressions, from [(15.11)](#eq-15.11) alone. The relations $`( * )`$ and $`( * * )`$ are less obvious, because without the $`\gamma^{0}`$ they are less directly related to the Dirac equation itself; but they too are independent of the choice of gamma matrices.

**15.3.4 Projectors onto the Positive and Negative Energy Solutions**

<sup>[▶ 43:40](https://www.youtube.com/watch?v=RAyFaeJCYWA&t=2620s)</sup>

Often we need projectors onto the spaces of positive and of negative energy solutions. The projector onto the space spanned by the $`u_{s}`$ can be defined as

<a id="eq-15.29"></a>

```math
P_{+} \equiv \frac{1}{2 i m} \sum_{s = 1 , 2} u_{s} ( k ) \, \bar{u}_{s} ( k ) , \qquad \text{(15.29)}
```

where the $`2 i m`$ comes from the normalization [(15.15)](#eq-15.15). Because $`u`$ and $`v`$ are orthogonal, [(15.14)](#eq-15.14), acting with $`P_{+}`$ on a general solution projects onto the part that involves only linear superpositions of the $`u_{s}`$. Using the properties of $`u`$, one can check that it is indeed a projector,

<a id="eq-15.30"></a>

```math
P_{+}^{2} = P_{+} . \qquad \text{(15.30)}
```

With a little more effort (left as an exercise; it can also be found in the book) one can further show that

<a id="eq-15.31"></a>

```math
P_{+} = \frac{i {k\!\!\!/} + m}{2 m} . \qquad \text{(15.31)}
```

Similarly, the projector onto the space of the $`v_{s}`$ is defined with $`- 2 i m`$, because of the minus sign in [(15.15)](#eq-15.15), and (again an exercise) can be written in a similar form:

<a id="eq-15.32"></a>

```math
P_{-} \equiv \frac{1}{- 2 i m} \sum_{s} v_{s} ( k ) \, \bar{v}_{s} ( k ) = \frac{- i {k\!\!\!/} + m}{2 m} . \qquad \text{(15.32)}
```

From the two expressions [(15.31)](#eq-15.31) and [(15.32)](#eq-15.32) one sees immediately that the two add up to one, and, taking the product and using [(15.11)](#eq-15.11), that

<a id="eq-15.33"></a>

```math
P_{+} + P_{-} = 1 , \qquad P_{+} P_{-} = P_{-} P_{+} = 0 . \qquad \text{(15.33)}
```

So they are indeed orthogonal projectors onto different spaces. This concludes our discussion of the classical solutions of the Dirac equation and their properties.

From the questions:

- We have seen hints that the theory describes spin $`\tfrac{1}{2}`$; would it not make more sense to define the angular momentum operator and look at its eigenvalues? For that one needs to quantize the theory, which is our next step. Once the theory is quantized, we can really find the angular momentum. Showing that this is spin $`\tfrac{1}{2}`$ is a problem of [problem set 8](53-problem-set-8.md).

<a id="s-15-4"></a>

## 15.4 Quantization of the Dirac Theory

<sup>[▶ 49:15](https://www.youtube.com/watch?v=RAyFaeJCYWA&t=2955s)</sup>

Having found the full set of classical solutions, we can now go to the quantum system. (On the board this part is headed "4.3 Quantization of the Dirac theory".) Recall that the action that gives the Dirac equation is

<a id="eq-15.34"></a>

```math
S = - i \int d^{4} x \; \bar{\psi} ( \gamma^{\mu} \partial_{\mu} - m ) \psi . \qquad \text{(15.34)}
```

Remember our procedure for quantizing a theory. We first find the canonical momentum; we impose the canonical commutation relations; and we expand the operators in terms of a complete set of classical solutions, which gives the solution of the operator equations.

**15.4.1 The Canonical Momentum: A Constrained System**

As in the complex scalar case, we can treat $`\psi`$ and $`\psi^{\dagger}`$ as independent variables. For the canonical momentum we are only interested in the part of the Lagrangian density that contains time derivatives. Writing $`\bar{\psi} = \psi^{\dagger} \gamma^{0}`$ and using $`( \gamma^{0} )^{2} = - 1`$,

<a id="eq-15.35"></a>

```math
\mathcal{L} = - i \psi^{\dagger} \gamma^{0} \gamma^{0} \partial_{0} \psi + \cdots = i \psi^{\dagger} \partial_{0} \psi + \cdots , \qquad \text{(15.35)}
```

and this is the only term with a time derivative of $`\psi`$, $`\bar{\psi}`$ or $`\psi^{\dagger}`$. Taking the derivative with respect to $`\partial_{0} \psi`$, we find the momentum conjugate to $`\psi`$; and since there is no time derivative on $`\psi^{\dagger}`$, the momentum conjugate to $`\psi^{\dagger}`$ vanishes:

<a id="eq-15.36"></a>

```math
\Pi_{\psi} = i \psi^{\dagger} , \qquad \Pi_{\psi^{\dagger}} = 0 . \qquad \text{(15.36)}
```

The second equation tells us that the Dirac system is a **constrained system**. Normally one finds the canonical momentum from the Lagrangian and then inverts that relation to obtain the Hamiltonian. But when a momentum is equal to zero, one cannot invert it: one cannot express $`\psi`$ or $`\psi^{\dagger}`$ in terms of $`\Pi`$ or $`\Pi^{\dagger}`$. This is a constraint.

Frankly, constrained systems are very annoying. A lot of formalism is needed to treat and to quantize them. Fortunately, in this case there is a simple trick to go around it. We will not use the full-fledged constrained quantization; the trick reaches the same answer.

From the questions:

- Are the canonical momenta not ill-defined, since one can integrate by parts and move the time derivative from $`\psi`$ to $`\psi^{\dagger}`$? Yes, there is this ambiguity. It is part of the reflection that this is a constrained system. Such constraints are typical of a first-order system: unlike the Klein–Gordon action, this one contains only one derivative rather than two, so it is not our standard system.

**15.4.2 The Trick: $`\psi^{\dagger}`$ as the Momentum**

<sup>[▶ 55:25](https://www.youtube.com/watch?v=RAyFaeJCYWA&t=3325s)</sup>

The first equation of [(15.36)](#eq-15.36) tells us that the canonical momentum conjugate to $`\psi`$ is in fact $`\psi^{\dagger}`$. This is also a little funny: in the standard story the canonical momentum is related to a time derivative, and here there is no time derivative, just $`\psi^{\dagger}`$ itself. It is another indication that we have a constraint. So we interpret $`\psi^{\dagger}`$ as the momentum rather than as a configuration variable, and rewrite the Lagrangian density by separating the term with the time derivative:

<a id="eq-15.37"></a>

```math
\begin{aligned} \mathcal{L} &= - i \bar{\psi} ( \gamma^{\mu} \partial_{\mu} - m ) \psi \\ &= i \psi^{\dagger} \partial_{0} \psi - i \bar{\psi} ( \gamma^{i} \partial_{i} - m ) \psi \\ &= \Pi_{\psi} \, \partial_{0} \psi - \mathcal{H} ( \Pi_{\psi} , \psi ) . \end{aligned} \qquad \text{(15.37)}
```

In the first term of the second line we read $`i \psi^{\dagger}`$ as the canonical momentum of $`\psi`$. The rest no longer involves a time derivative: it contains only $`\psi^{\dagger}`$ and $`\psi`$ with spatial derivatives, so it is a function of $`\Pi_{\psi}`$ and $`\psi`$ and their spatial derivatives. With $`\psi^{\dagger}`$ interpreted as the canonical momentum, the Lagrangian density thus has exactly the form of the transformation that takes one from the Lagrangian density to the Hamiltonian, and we can simply interpret the rest as the Hamiltonian. Now $`\psi^{\dagger}`$ is the momentum and $`\psi`$ is the coordinate, and together they form the full phase space,

<a id="eq-15.38"></a>

```math
( \psi^{\dagger} , \psi ) = \text{phase space} , \qquad \text{(15.38)}
```

whereas before we would have interpreted them as the configuration space. The Hamiltonian density is

<a id="eq-15.39"></a>

```math
\mathcal{H} = i \bar{\psi} ( \gamma^{i} \partial_{i} - m ) \psi . \qquad \text{(15.39)}
```

With this we are back in the standard formalism.

From the questions:

- $`\psi^{\dagger}`$ can no longer be interpreted as a field different from $`\psi`$: it is the canonical momentum. If they were two different fields, $`\psi`$ and $`\psi^{\dagger}`$ would commute. Now that $`\psi^{\dagger}`$ is the canonical momentum, they no longer commute.
- If one pulls the $`\gamma^{0}`$ out of $`\bar{\psi}`$ in [(15.39)](#eq-15.39), this is essentially the Hamiltonian on the right-hand side of the earlier version of the Dirac equation, the one written with $`\alpha`$ and $`\beta`$.
- Is it a problem that time is treated differently, so that this is no longer Lorentz invariant? When one quantizes, one always has to treat time separately; we did the same for the Klein–Gordon equation in the scalar theory. The Lorentz symmetry then comes out in the properties of the states.
- The momentum is now just the conjugate of $`\psi`$, so the system is still constrained? Yes; that is why it is called a constrained system. The trick is a shortcut, so that we do not have to go through the intricacies of constrained quantization.

**15.4.3 Canonical Quantization**

<sup>[▶ 1:02:10](https://www.youtube.com/watch?v=RAyFaeJCYWA&t=3730s)</sup>

Now the canonical quantization becomes easy: $`\psi`$ is the coordinate and $`\Pi_{\psi}`$ is the momentum.

(i) By definition, their equal-time commutator gives the delta function. Since $`\psi`$ has four components, so has the momentum; we suppress its subscript $`\psi`$, since there is only one variable here, and write

<a id="eq-15.40"></a>

```math
[ \psi_{\alpha} ( t , \vec{x} ) , \Pi_{\beta} ( t , \vec{x}' ) ] = i \delta^{( 3 )} ( \vec{x} - \vec{x}' ) \, \delta_{\alpha \beta} , \qquad \alpha , \beta = 1 , \cdots , 4 , \qquad \text{(15.40)}
```

where $`\alpha`$, $`\beta`$ are spinor indices. With $`\Pi = i \psi^{\dagger}`$ this is equivalent to

<a id="eq-15.41"></a>

```math
[ \psi_{\alpha} ( t , \vec{x} ) , \psi_{\beta}^{\dagger} ( t , \vec{x}' ) ] = \delta_{\alpha \beta} \, \delta^{( 3 )} ( \vec{x} - \vec{x}' ) . \qquad \text{(15.41)}
```

(ii) We expand $`\psi ( x )`$ in terms of the complete basis of classical solutions. Again we integrate over all spatial momenta, with the same factor $`1 / \sqrt{2 \omega_{\vec{k}}}`$ for convenience as in the scalar case, and now we also sum over all the solutions $`s = 1 , 2`$. The complete set of solutions consists of the $`u`$ and the $`v`$, and we call their coefficients $`a`$ and $`b`$:

<a id="eq-15.42"></a>

```math
\psi ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \sum_{s = 1 , 2} \left[ a_{\vec{k}}^{( s )} \, u_{s} \, e^{i k \cdot x} + b_{\vec{k}}^{( s )} \, v_{s} \, e^{- i k \cdot x} \right] . \qquad \text{(15.42)}
```

Taking the conjugate of [(15.42)](#eq-15.42) to get $`\psi^{\dagger}`$ and inserting both into [(15.41)](#eq-15.41), one finds the commutation relations between the $`a`$ and the $`b`$:

<a id="eq-15.43"></a>

```math
[ a_{\vec{k}}^{( s )} , ( a_{\vec{k}'}^{( t )} )^{\dagger} ] = [ b_{\vec{k}}^{( s )} , ( b_{\vec{k}'}^{( t )} )^{\dagger} ] = ( 2 \pi )^{3} \, \delta_{s t} \, \delta^{( 3 )} ( \vec{k} - \vec{k}' ) , \qquad \text{with all others } 0 . \qquad \text{(15.43)}
```

As in the scalar case, we can define the vacuum $`| 0 \rangle`$ to be annihilated by all the $`a`$ and $`b`$,

<a id="eq-15.44"></a>

```math
a_{\vec{k}}^{( s )} | 0 \rangle = b_{\vec{k}}^{( s )} | 0 \rangle = 0 , \qquad s = 1 , 2 , \qquad \text{(15.44)}
```

and in principle we can now build the Hilbert space.

From the questions:

- Since the momentum is $`i \psi^{\dagger}`$, there is no factor $`i`$ on the right-hand side of [(15.41)](#eq-15.41), only $`\delta_{\alpha \beta}`$ and the delta function. (On the board the $`i`$ was first written there and then removed.)

**15.4.4 Two Problems**

<sup>[▶ 1:09:25](https://www.youtube.com/watch?v=RAyFaeJCYWA&t=4165s)</sup>

All this looks pretty straightforward. But we actually have problems.

**(1) Bosons?** We are supposed to describe spin-$`\tfrac{1}{2}`$ particles. Then why do we find bosons? The relations [(15.43)](#eq-15.43) are the commutation relations of bosons: the $`a`$ for different $`\vec{k}`$ commute with each other. As we discussed in the scalar case, when all the $`a`$ commute, the particles that are created can be exchanged arbitrarily: the states are symmetric, and these are bosons. But fermions are supposed to obey the Pauli principle: one should get a minus sign when two of them are exchanged. So this does not look right. We seem to be finding bosons rather than fermions.

**(2) The Hamiltonian.** The Hamiltonian is the integral of the Hamiltonian density [(15.39)](#eq-15.39). Inserting the mode expansion [(15.42)](#eq-15.42), one finds

<a id="eq-15.45"></a>

```math
\begin{aligned} H = \int d^{3} \vec{x} \; \mathcal{H} &= i \int d^{3} x \; \bar{\psi} ( \gamma^{i} \partial_{i} - m ) \psi \\ &= \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, \omega_{\vec{k}} \sum_{s = 1 , 2} \left( ( a_{\vec{k}}^{( s )} )^{\dagger} a_{\vec{k}}^{( s )} - ( b_{\vec{k}}^{( s )} )^{\dagger} b_{\vec{k}}^{( s )} \right) + \text{const} , \end{aligned} \qquad \text{(15.45)}
```

up to some infinite constants. Something here is problematic: because of the minus sign, the energy is not positive definite. By exciting a lot of the $`b`$ particles, one can make the energy as negative as one wants. This is a theory with energy unbounded from below, and such a theory does not make sense. It means that the vacuum $`| 0 \rangle`$ is unstable. So there must be something wrong with this procedure.

> [!NOTE]
> **Note by Claude.** The lecture does not write out the calculation. It is shortest with the form $`H = i \int d^{3} x \, \psi^{\dagger} \partial_{0} \psi`$ of [(15.53)](#eq-15.53) below. In [(15.42)](#eq-15.42) the time derivative gives a factor $`- i \omega_{\vec{k}}`$ on the terms with $`u`$ and $`+ i \omega_{\vec{k}}`$ on the terms with $`v`$; the cross terms contain $`u_{r}^{\dagger} ( \vec{k} ) v_{s} ( - \vec{k} )`$ or $`v_{r}^{\dagger} ( \vec{k} ) u_{s} ( - \vec{k} )`$ and vanish by $`( * * )`$, [(15.27)](#eq-15.27); and by $`( * )`$, [(15.26)](#eq-15.26), $`u_{r}^{\dagger} u_{s} = v_{r}^{\dagger} v_{s} = 2 \omega_{\vec{k}} \, \delta_{r s}`$ cancels the $`1 / 2 \omega_{\vec{k}}`$ of the expansion. This is where the relative minus sign comes from. The calculation is problem 3 (b) of [problem set 8](53-problem-set-8.md), there with the operators of [(15.47)](#eq-15.47) (and $`c`$ written for $`b`$).

**15.4.5 The Fix: Anticommutators**

<sup>[▶ 1:14:25](https://www.youtube.com/watch?v=RAyFaeJCYWA&t=4465s)</sup>

There is a very quick fix to this problem, invented by Jordan. He recognized that here one should not impose the standard commutation relations: each commutator is changed into an anticommutator. (A curly bracket means the anticommutator.) So in [(15.40)](#eq-15.40) and [(15.41)](#eq-15.41) the commutator becomes an anticommutator, with the same right-hand side,

<a id="eq-15.46"></a>

```math
\{ \psi_{\alpha} ( t , \vec{x} ) , \psi_{\beta}^{\dagger} ( t , \vec{x}' ) \} = \delta_{\alpha \beta} \, \delta^{( 3 )} ( \vec{x} - \vec{x}' ) . \qquad \text{(15.46)}
```

With anticommutators we also change, as a convention, the coefficient $`b`$ in the expansion [(15.42)](#eq-15.42) into $`b^{\dagger}`$, as we did for the complex scalar field:

<a id="eq-15.47"></a>

```math
\psi ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \sum_{s = 1 , 2} \left[ a_{\vec{k}}^{( s )} \, u_{s} \, e^{i k \cdot x} + ( b_{\vec{k}}^{( s )} )^{\dagger} \, v_{s} \, e^{- i k \cdot x} \right] . \qquad \text{(15.47)}
```

Then the relations [(15.43)](#eq-15.43) become anticommutators as well,

<a id="eq-15.48"></a>

```math
\{ a_{\vec{k}}^{( s )} , ( a_{\vec{k}'}^{( t )} )^{\dagger} \} = \{ b_{\vec{k}}^{( s )} , ( b_{\vec{k}'}^{( t )} )^{\dagger} \} = ( 2 \pi )^{3} \, \delta_{s t} \, \delta^{( 3 )} ( \vec{k} - \vec{k}' ) , \qquad \text{with all others } 0 , \qquad \text{(15.48)}
```

and the minus sign in the Hamiltonian [(15.45)](#eq-15.45) becomes a plus sign:

<a id="eq-15.49"></a>

```math
H = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, \omega_{\vec{k}} \sum_{s = 1 , 2} \left( ( a_{\vec{k}}^{( s )} )^{\dagger} a_{\vec{k}}^{( s )} + ( b_{\vec{k}}^{( s )} )^{\dagger} b_{\vec{k}}^{( s )} \right) + \text{const} . \qquad \text{(15.49)}
```

Not only that. Now all the $`a`$, and all the $`b`$, for different $`s`$ and $`t`$ anticommute with each other:

<a id="eq-15.50"></a>

```math
\{ a_{\vec{k}}^{( s )} , a_{\vec{k}'}^{( t )} \} = 0 , \qquad \{ b_{\vec{k}}^{( s )} , b_{\vec{k}'}^{( t )} \} = 0 . \qquad \text{(15.50)}
```

This means that if we create a particle with $`a_{\vec{k}}^{\dagger}`$ and another one with $`a_{\vec{k}'}^{\dagger}`$, then, since the two operators anticommute, exchanging them gives a minus sign:

<a id="eq-15.51"></a>

```math
a_{\vec{k}}^{\dagger} \, a_{\vec{k}'}^{\dagger} | 0 \rangle = - a_{\vec{k}'}^{\dagger} \, a_{\vec{k}}^{\dagger} | 0 \rangle . \qquad \text{(15.51)}
```

That is precisely the minus sign of the Pauli principle, of the statistics of fermions. So changing the commutators into anticommutators solves both problems: the energy is now bounded from below, and we really describe particles that obey the Pauli principle.

**15.4.6 Why Commutators Cannot Work**

<sup>[▶ 1:17:53](https://www.youtube.com/watch?v=RAyFaeJCYWA&t=4673s)</sup>

A remark on why something unconventional is needed here. Even without doing the calculation of [(15.45)](#eq-15.45), one can already conclude from the Hamiltonian density [(15.39)](#eq-15.39) that this $`H`$ cannot be bounded from below, for the following reason. From the Dirac equation,

<a id="eq-15.52"></a>

```math
( \gamma^{\mu} \partial_{\mu} - m ) \psi = 0 \qquad \Longrightarrow \qquad ( \gamma^{i} \partial_{i} - m ) \psi = - \gamma^{0} \partial_{0} \psi . \qquad \text{(15.52)}
```

The Dirac equation is now an operator equation, and $`\psi`$ satisfies it. Inserting it into [(15.39)](#eq-15.39), we find

<a id="eq-15.53"></a>

```math
H = i \int d^{3} x \; \psi^{\dagger} \partial_{0} \psi . \qquad \text{(15.53)}
```

So $`H`$ is $`\psi^{\dagger}`$ times the time derivative of $`\psi`$. But $`\psi`$ is expanded in both the positive energy and the negative energy solutions, and because this is a first time derivative, it gives either a positive or a negative $`\omega`$, depending on which solution it acts on. If $`\psi`$ and $`\psi^{\dagger}`$ were conventional functions, this quantity could not be positive definite. So one has to do something more radical. What we did is to make them into objects that anticommute; and when they anticommute, this turns out to be a positive definite quantity.

---

[← Lecture 14 Notes](17a-lecture-14-notes.md) · [Contents](00-contents.md) · [Lecture 15: transcript](18-lecture-15-classical-solutions-of-dirac-equations.md) · [Lecture 16 Notes →](19a-lecture-16-notes.md)
